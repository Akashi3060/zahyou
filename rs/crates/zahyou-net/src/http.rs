//! HTTP の共通部分: エージェントの作り方、本文の読み取り、続きからダウンロードする処理。

use crate::NetError;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};
use ureq::Agent;
use zahyou_i18n::{tr, trf};

/// 本文を 1 回に読む大きさ。
const CHUNK: usize = 256 << 10;
/// 読んだが、まだファイルに書いていない塊の数の上限
const QUEUE: usize = 8;
/// 中止を見る間隔
const POLL: Duration = Duration::from_millis(50);
/// 本文の途中で、これだけ何も届かなければ切れたとみなす(続きから頼み直す)
const STALL: Duration = Duration::from_secs(60);
/// 大きさの分からないものをダウンロードするときの上限
const MAX_UNKNOWN: u64 = 1 << 30;

/// 全体の待ち時間を決めたエージェント。`status_err` が偽なら 4xx/5xx も Ok で返す。
pub(crate) fn agent(timeout: Duration, status_err: bool) -> Agent {
    Agent::config_builder()
        .timeout_global(Some(timeout))
        .http_status_as_error(status_err)
        .build()
        .into()
}

/// ダウンロード用のエージェント。全体の上限は付けず、つなぐ・応答を待つ・本文を受ける の段階ごとに上限を置く。
/// 本文の上限は 1 回の要求ぶん(セグメントの大きさ)にかかる。
pub(crate) fn download_agent(recv_body: Duration) -> Agent {
    Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(30)))
        .timeout_recv_response(Some(Duration::from_secs(120)))
        .timeout_recv_body(Some(recv_body))
        .http_status_as_error(false)
        .build()
        .into()
}

/// ureq のエラーを 1 行の説明にする(Python 版の `type(e).__name__` の代わり)。
pub(crate) fn describe(e: &ureq::Error) -> String {
    match e {
        ureq::Error::StatusCode(c) => format!("HTTP {c}"),
        ureq::Error::Timeout(t) => trf!("時間切れ ({t})", "Timed out ({t})"),
        ureq::Error::Io(io) => trf!("通信エラー ({io})", "Communication error ({io})"),
        ureq::Error::HostNotFound => tr("宛先が見つかりません", "Host not found").into(),
        other => other.to_string(),
    }
}

/// 本文を文字列で読む(上限 `limit` バイト)。
pub(crate) fn read_text(resp: &mut ureq::http::Response<ureq::Body>, limit: u64) -> Result<String, String> {
    resp.body_mut()
        .with_config()
        .limit(limit)
        .read_to_string()
        .map_err(|e| describe(&e))
}

/// サーバーの応答をログやエラーの文に入れるときに切る(行が何 MB にもなると、画面が重くなる)。
pub(crate) fn brief(s: &str) -> String {
    const MAX: usize = 200;
    match s.char_indices().nth(MAX) {
        Some((i, _)) => format!("{}…", &s[..i]),
        None => s.to_string(),
    }
}

/// 要求 f を別のスレッドで走らせ、中止のフラグを 50 ms ごとに見ながら終わるのを待つ。
///
/// 中止なら f の終わりを待たずに Err(Cancelled) を返し、f に渡したフラグ(abandon)を立てる(画像の本文の読み出しは
/// それを見て止まる)。f はそのまま裏で時間切れまで続くことがあるが、結果は捨てる。スレッドを作れなければ
/// その場で走らせる(そのときは中止を待てない)。
pub(crate) fn run_stoppable<T: Send + 'static>(
    stop: &dyn Fn() -> bool,
    f: impl FnOnce(Arc<AtomicBool>) -> Result<T, String> + Send + 'static,
) -> Result<T, NetError> {
    if stop() {
        return Err(NetError::Cancelled);
    }
    let abandon = Arc::new(AtomicBool::new(false));
    let (tx, rx) = mpsc::channel();
    let slot = Arc::new(std::sync::Mutex::new(Some(f)));
    let (slot2, abandon2) = (slot.clone(), abandon.clone());
    let spawned = std::thread::Builder::new().name("net-request".into()).spawn(move || {
        let f = slot2.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(f) = f {
            let _ = tx.send(f(abandon2));
        }
    });
    if spawned.is_err() {
        // スレッドを作れない(リソース不足)。中止は待てないが、その場で投げる
        let f = slot.lock().unwrap_or_else(|e| e.into_inner()).take();
        return match f {
            Some(f) => f(abandon).map_err(NetError::Failed),
            None => Err(NetError::Failed(tr("要求を始められませんでした", "Could not start the request").into())),
        };
    }
    loop {
        if stop() {
            abandon.store(true, Ordering::Relaxed);
            return Err(NetError::Cancelled);
        }
        match rx.recv_timeout(POLL) {
            Ok(r) => return r.map_err(NetError::Failed),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            // f が panic した
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(NetError::Failed(tr("要求の途中で問題が起きました", "A problem occurred during the request").into())),
        }
    }
}

/// HEAD で大きさ(Content-Length)を聞く。
pub(crate) fn head_size(agent: &Agent, url: &str) -> Result<u64, String> {
    let resp = agent
        .head(url)
        .header("Accept-Encoding", "identity")
        .call()
        .map_err(|e| describe(&e))?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status().as_u16()));
    }
    resp.headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<u64>().ok())
        .ok_or_else(|| tr("Content-Length がありません", "Content-Length is missing").to_string())
}

/// 中止を見ながら待つ(sleep)。
pub(crate) fn sleep_with_stop(d: Duration, stop: &dyn Fn() -> bool) -> bool {
    let end = Instant::now() + d;
    while Instant::now() < end {
        if stop() {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50).min(end - Instant::now()));
    }
    !stop()
}

/// 続きからダウンロードする処理の設定。
#[derive(Clone, Debug)]
pub(crate) struct ResumeOpts {
    /// 1 回の要求で頼む大きさ(Range の幅)
    pub segment: u64,
    /// 失敗してよい回数(Python 版の retries=5)
    pub retries: u32,
    /// 待ち時間の単位。n 回目の失敗のあと min(2^n, 20) × これ だけ待つ
    pub retry_unit: Duration,
    /// 1 セグメントの本文を受け取る上限
    pub segment_timeout: Duration,
    /// 追加のヘッダー
    pub headers: Vec<(String, String)>,
}

impl Default for ResumeOpts {
    fn default() -> Self {
        ResumeOpts {
            segment: 8 << 20,
            retries: 5,
            retry_unit: Duration::from_secs(1),
            segment_timeout: Duration::from_secs(240),
            headers: Vec::new(),
        }
    }
}

/// 1 回の要求の結果。
enum Step {
    /// 進んだ(続きを頼む)
    Progress,
    /// サーバーが Range に応えない。最初から全体を頼み直す
    NoRange,
}

/// `url` を `part` へダウンロードする。`part` に途中まであれば Range で続きから。
///
/// `total` が分かっていれば(Some)、`part` がその大きさになったら終わり。分からなければ(None)
/// 全体を 1 回で頼み、終わりまで読む。`account(+n / -n)` で進み具合(バイト)を伝える。
/// 戻り値 Ok は `part` が揃ったこと。
#[allow(clippy::too_many_arguments)]
pub(crate) fn resume_download(
    url: &str,
    part: &Path,
    total: Option<u64>,
    opts: &ResumeOpts,
    account: &mut dyn FnMut(i64),
    stop: &dyn Fn() -> bool,
    log: &dyn Fn(&str),
    name: &str,
) -> Result<(), NetError> {
    let seg_agent = download_agent(opts.segment_timeout);
    let mut range_ok = total.is_some();
    let mut failures = 0u32;
    loop {
        if stop() {
            return Err(NetError::Cancelled);
        }
        let mut have = std::fs::metadata(part).map(|m| m.len()).unwrap_or(0);
        if let Some(t) = total {
            if have > t {
                // 壊れている(向こうより大きい)。2 つの zahyou が同じファイルに書いているとくり返すので、失敗に数える
                failures += 1;
                if failures > opts.retries {
                    return Err(NetError::Failed(trf!("{name}: あきらめました (大きさが合いません)", "{name}: gave up (size mismatch)")));
                }
                std::fs::remove_file(part).map_err(|e| NetError::Failed(trf!("    {name}: 消せません ({e})", "    {name}: cannot delete ({e})")))?;
                account(-(have as i64));
                have = 0;
            }
            if have == t {
                if t == 0 {
                    File::create(part).map_err(|e| NetError::Failed(trf!("書き込めません ({e})", "Cannot write ({e})")))?;
                }
                flush_to_disk(part);
                return Ok(());
            }
        }
        let r = if range_ok {
            request_segment(seg_agent.clone(), url, part, have, total.unwrap_or(0), opts, account, stop)
        } else {
            request_whole(url, part, have, total, opts, account, stop)
        };
        match r {
            Ok(Step::Progress) => {
                if total.is_none() {
                    flush_to_disk(part);
                    return Ok(());
                }
            }
            Ok(Step::NoRange) => {
                range_ok = false;
            }
            Err(NetError::Cancelled) => return Err(NetError::Cancelled),
            Err(NetError::Failed(why)) => {
                if stop() {
                    return Err(NetError::Cancelled);
                }
                failures += 1;
                log(&trf!(
                    "    {name}: {why} ({failures}/{}) 続きから再開します",
                    "    {name}: {why} ({failures}/{}) resuming",
                    opts.retries
                ));
                if failures >= opts.retries {
                    log(&trf!("    {name}: あきらめました。", "    {name}: giving up."));
                    return Err(NetError::Failed(trf!("{name}: あきらめました ({why})", "{name}: gave up ({why})")));
                }
                let wait = opts.retry_unit.saturating_mul(2u32.saturating_pow(failures).min(20));
                if !sleep_with_stop(wait, stop) {
                    return Err(NetError::Cancelled);
                }
            }
        }
    }
}

/// 書いたものをディスクまで届かせる(直後に電源が切れても、中身がゼロのファイルを正しい名前で残さない)。
fn flush_to_disk(part: &Path) {
    if let Ok(f) = OpenOptions::new().write(true).open(part) {
        let _ = f.sync_all();
    }
}

/// 応答の頭
struct Head {
    status: u16,
    content_range: Option<String>,
    content_length: Option<u64>,
}

/// 裏のスレッドから届くもの
enum Piece {
    Head(Head),
    Data(Vec<u8>),
    End,
    Fail(String),
}

/// 通信を裏のスレッドで行い、届いたものを受け取る口。通信が黙って止まっても、待つ側は 50 ms ごとに中止を見られる。
/// 待つ側がやめる(この値を捨てる)と、裏のスレッドは次に渡そうとしたときか、通信の時間切れで終わる。
struct Incoming {
    rx: mpsc::Receiver<Piece>,
}

impl Incoming {
    fn start(agent: Agent, url: &str, headers: Vec<(String, String)>) -> Result<Incoming, NetError> {
        let (tx, rx) = mpsc::sync_channel(QUEUE);
        let url = url.to_string();
        std::thread::Builder::new()
            .name("net-download".into())
            .spawn(move || {
                let mut req = agent.get(&url);
                for (k, v) in &headers {
                    req = req.header(k, v);
                }
                let mut resp = match req.call() {
                    Ok(r) => r,
                    Err(e) => {
                        let _ = tx.send(Piece::Fail(describe(&e)));
                        return;
                    }
                };
                let text = |k: &str| resp.headers().get(k).and_then(|v| v.to_str().ok()).map(|s| s.trim().to_string());
                let head = Head {
                    status: resp.status().as_u16(),
                    content_range: text("content-range"),
                    content_length: text("content-length").and_then(|s| s.parse().ok()),
                };
                if tx.send(Piece::Head(head)).is_err() {
                    return;
                }
                let mut reader = resp.body_mut().as_reader();
                let mut buf = vec![0u8; CHUNK];
                loop {
                    let piece = match reader.read(&mut buf) {
                        Ok(0) => Piece::End,
                        Ok(n) => Piece::Data(buf[..n].to_vec()),
                        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(e) => Piece::Fail(trf!("受信エラー ({e})", "Receive error ({e})")),
                    };
                    let last = !matches!(piece, Piece::Data(_));
                    if tx.send(piece).is_err() || last {
                        return;
                    }
                }
            })
            .map_err(|e| NetError::Failed(trf!("要求を始められませんでした ({e})", "Could not start the request ({e})")))?;
        Ok(Incoming { rx })
    }

    /// 次に届くものを待つ。中止なら Cancelled、`limit` の間何も届かなければ Failed。
    fn next(&self, limit: Duration, stop: &dyn Fn() -> bool) -> Result<Piece, NetError> {
        let end = Instant::now() + limit;
        loop {
            if stop() {
                return Err(NetError::Cancelled);
            }
            match self.rx.recv_timeout(POLL) {
                Ok(Piece::Fail(why)) => return Err(NetError::Failed(why)),
                Ok(p) => return Ok(p),
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err(NetError::Failed(tr("要求の途中で問題が起きました", "A problem occurred during the request").into()));
                }
                Err(mpsc::RecvTimeoutError::Timeout) if Instant::now() >= end => {
                    return Err(NetError::Failed(trf!(
                        "{} 秒間何も届きません",
                        "Nothing received for {} seconds",
                        limit.as_secs()
                    )));
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
    }

    /// 応答の頭を待つ(つなぐ 30 秒 + 応答 120 秒の上限はエージェントが見る。名前解決には上限が無いので、少し長めに切る)。
    fn head(&self, stop: &dyn Fn() -> bool) -> Result<Head, NetError> {
        match self.next(Duration::from_secs(180), stop)? {
            Piece::Head(h) => Ok(h),
            _ => Err(NetError::Failed(tr("応答を読めません", "Cannot read the response").into())),
        }
    }

    /// 本文をファイルへ書く。`limit` より多く届いたら Err(余分は書かない)。
    fn copy_to(&self, mut file: File, limit: u64, account: &mut dyn FnMut(i64), stop: &dyn Fn() -> bool) -> Result<u64, NetError> {
        let mut got = 0u64;
        loop {
            match self.next(STALL, stop)? {
                Piece::Data(b) => {
                    if got + b.len() as u64 > limit {
                        return Err(NetError::Failed(trf!(
                            "頼んだ大きさ ({limit} バイト) より多く届きました",
                            "Received more than the requested size ({limit} bytes)"
                        )));
                    }
                    file.write_all(&b).map_err(|e| NetError::Failed(trf!("書き込めません ({e})", "Cannot write ({e})")))?;
                    got += b.len() as u64;
                    account(b.len() as i64);
                }
                _ => {
                    file.flush().map_err(|e| NetError::Failed(trf!("書き込めません ({e})", "Cannot write ({e})")))?;
                    return Ok(got);
                }
            }
        }
    }
}

fn request_headers(opts: &ResumeOpts, range: Option<String>) -> Vec<(String, String)> {
    let mut h: Vec<(String, String)> = range.map(|r| ("Range".to_string(), r)).into_iter().collect();
    h.push(("Accept-Encoding".into(), "identity".into()));
    h.extend(opts.headers.iter().cloned());
    h
}

/// Range で `have` から 1 セグメントぶんを頼む。
#[allow(clippy::too_many_arguments)]
fn request_segment(
    agent: Agent,
    url: &str,
    part: &Path,
    have: u64,
    total: u64,
    opts: &ResumeOpts,
    account: &mut dyn FnMut(i64),
    stop: &dyn Fn() -> bool,
) -> Result<Step, NetError> {
    // 呼ぶ側は have < total を保証している。セグメントの大きさが 0 でも 1 バイトずつは進む
    let end = have.saturating_add(opts.segment.max(1)).min(total) - 1;
    let inc = Incoming::start(agent, url, request_headers(opts, Some(format!("bytes={have}-{end}"))))?;
    let head = inc.head(stop)?;
    match head.status {
        206 => {
            // Content-Range: bytes a-b/c の a が have と合うか
            let start = head
                .content_range
                .as_deref()
                .and_then(|s| s.strip_prefix("bytes "))
                .and_then(|s| s.split('-').next())
                .and_then(|s| s.trim().parse::<u64>().ok());
            if start != Some(have) {
                return Err(NetError::Failed(trf!(
                    "続きの位置が合いません ({start:?} != {have})",
                    "Resume position does not match ({start:?} != {have})"
                )));
            }
            let want = end - have + 1;
            let file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(part)
                .map_err(|e| NetError::Failed(trf!("書き込めません ({e})", "Cannot write ({e})")))?;
            let got = inc.copy_to(file, want, account, stop)?;
            if got != want {
                return Err(NetError::Failed(trf!(
                    "途中で切れました ({got} / {want} バイト)",
                    "Connection cut off midway ({got} / {want} bytes)"
                )));
            }
            Ok(Step::Progress)
        }
        200 => Ok(Step::NoRange),
        s => Err(NetError::Failed(format!("HTTP {s}"))),
    }
}

/// Range を使わずに全体を頼む(サーバーが Range に応えないとき・大きさが分からないとき)。
fn request_whole(
    url: &str,
    part: &Path,
    have: u64,
    total: Option<u64>,
    opts: &ResumeOpts,
    account: &mut dyn FnMut(i64),
    stop: &dyn Fn() -> bool,
) -> Result<Step, NetError> {
    // 本文の上限は大きさに合わせて伸ばす(20 KB/s を下回ったら打ち切り)
    let budget = match total {
        Some(t) => opts.segment_timeout.max(Duration::from_secs(60 + t / 20_000)),
        None => Duration::from_secs(3600),
    };
    let inc = Incoming::start(download_agent(budget), url, request_headers(opts, None))?;
    let head = inc.head(stop)?;
    if head.status != 200 {
        return Err(NetError::Failed(format!("HTTP {}", head.status)));
    }
    // 違うもの(ログイン画面の HTML など)が返ってきたなら、途中までのぶんを消す前にやめる
    if let (Some(t), Some(l)) = (total, head.content_length)
        && t != l
    {
        return Err(NetError::Failed(trf!("大きさが違います ({l} != {t})", "The size does not match ({l} != {t})")));
    }
    // 最初から書き直す
    let file = File::create(part).map_err(|e| NetError::Failed(trf!("書き込めません ({e})", "Cannot write ({e})")))?;
    account(-(have as i64));
    let got = inc.copy_to(file, total.unwrap_or(MAX_UNKNOWN), account, stop)?;
    if let Some(t) = total
        && got != t
    {
        return Err(NetError::Failed(trf!(
            "途中で切れました ({got} / {t} バイト)",
            "Connection cut off midway ({got} / {t} bytes)"
        )));
    }
    Ok(Step::Progress)
}
