//! VizieR のミラーを順に試す(1 つ目が止まっていたら 2 つ目へ)ことを、テスト用のサーバーで確かめる。
mod common;

use common::*;
use zahyou_net::target;

/// VizieR の TSV(星 1 つ)。
const ONE_STAR: &str = "#\n#   VizieR Astronomical Server\n#RESOURCE=yCat_1355\n\
RA_ICRS\tDE_ICRS\tGmag\ndeg\tdeg\tmag\n-------------\t-------------\t---------\n\
061.91200000\t+41.98626200\t13.08\n\n";

/// VizieR の TSV(該当なし。表が無い)。
const NO_STAR: &str = "#\n#   VizieR Astronomical Server\n#RESOURCE=\n#Name:\n#Title:\n";

fn logger() -> (std::sync::Arc<std::sync::Mutex<Vec<String>>>, impl Fn(&str)) {
    let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let l2 = log.clone();
    (log, move |m: &str| l2.lock().unwrap().push(m.to_string()))
}

/// 1 つ目が 404(止まっているときの案内のページ)なら 2 つ目に問い合わせ、そのことをログに書く。
#[test]
fn falls_back_when_first_returns_404() {
    let srv = TestServer::start(|req: &Req| {
        if req.path.starts_with("/a") {
            Resp::new(404, "<html><body>This page is currently unavailable.</body></html>")
        } else {
            Resp::new(200, ONE_STAR)
        }
    });
    let (a, b) = (format!("{}/a", srv.url()), format!("{}/b", srv.url()));
    let (log, lg) = logger();
    let (row, n) = target::gaia_nearest_any(61.912, 41.98626, &[a.as_str(), b.as_str()], &lg).unwrap().unwrap();
    assert_eq!(n, 1);
    assert!((row.ra - 61.912).abs() < 1e-9 && row.gmag == Some(13.08));
    let log = log.lock().unwrap();
    assert_eq!(log.len(), 1, "{log:?}");
    assert!(log[0].contains(&b) && log[0].contains("HTTP 404"), "{}", log[0]);
}

/// 200 でも VizieR の TSV でない応答(HTML)は失敗として次へ進む。
#[test]
fn falls_back_when_first_is_not_vizier() {
    let srv = TestServer::start(|req: &Req| {
        if req.path.starts_with("/a") {
            Resp::new(200, "<!doctype html><title>Temporarily unavailable</title>")
        } else {
            Resp::new(200, ONE_STAR)
        }
    });
    let (a, b) = (format!("{}/a", srv.url()), format!("{}/b", srv.url()));
    let (_log, lg) = logger();
    assert!(target::gaia_nearest_any(61.912, 41.98626, &[a.as_str(), b.as_str()], &lg).unwrap().is_some());
    assert!(target::gaia_nearest(61.912, 41.98626, &a).unwrap_err().contains("VizieR の応答ではありません"));
}

/// 1 つ目が「該当なし」と答えたら、それが答え(2 つ目には問い合わせない)。
#[test]
fn no_star_is_an_answer() {
    let srv = TestServer::start(|req: &Req| if req.path.starts_with("/a") { Resp::new(200, NO_STAR) } else { Resp::new(200, ONE_STAR) });
    let (a, b) = (format!("{}/a", srv.url()), format!("{}/b", srv.url()));
    let (log, lg) = logger();
    assert!(target::gaia_nearest_any(61.912, 41.98626, &[a.as_str(), b.as_str()], &lg).unwrap().is_none());
    assert!(!srv.requests().iter().any(|q| q.path.starts_with("/b")));
    assert!(log.lock().unwrap().is_empty());
}

/// どこも答えなければ、全部の失敗をまとめて返す。
#[test]
fn all_fail() {
    let srv = TestServer::start(|_req: &Req| Resp::new(503, "busy"));
    let (a, b) = (format!("{}/a", srv.url()), format!("{}/b", srv.url()));
    let (_log, lg) = logger();
    let e = target::gaia_nearest_any(61.912, 41.98626, &[a.as_str(), b.as_str()], &lg).unwrap_err();
    assert!(e.contains(&a) && e.contains(&b) && e.contains("HTTP 503"), "{e}");
    assert!(target::gaia_nearest_any(0.0, 0.0, &[], &lg).is_err());
}

/// 名前の検索の流れでも、CDS の VizieR が止まっていれば予備のミラーの Gaia DR3 で精密化する。
#[test]
fn resolve_uses_second_vizier() {
    let d = temp_dir("vizier-fallback-cache");
    let cache = d.join("cache.json");
    let srv = TestServer::start(|req: &Req| {
        if req.path.contains("SNV") {
            Resp::new(200, "%J 061.912000000 +41.986262000 = 04:07:38.88 +41:59:10.5\n")
        } else if req.path.starts_with("/cds") {
            Resp::new(404, "<html>unavailable</html>")
        } else {
            Resp::new(200, ONE_STAR)
        }
    });
    let base = format!("{}/sesame/", srv.url());
    let (a, b) = (format!("{}/cds", srv.url()), format!("{}/harvard", srv.url()));
    let (log, lg) = logger();
    let r = target::resolve_target_with("Some Star", true, &cache, None, &[base.as_str()], &[a.as_str(), b.as_str()], &lg).unwrap();
    assert!(r.note.contains("Gaia DR3 で精密化"), "{}", r.note);
    assert_eq!(r.gaia.map(|g| g.1), Some(1));
    assert!(log.lock().unwrap().iter().any(|m| m.contains("予備のミラー")));
}
