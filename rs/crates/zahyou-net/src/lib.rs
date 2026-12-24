//! zahyou のネットワークまわり(画面に依存しない)。
//!
//! - 更新: GitHub Releases の最新版と動いている exe を SHA256 で突き合わせ、改名方式で入れ替える([`update`])
//! - インデックスファイル: astrometry.net 形式のインデックスファイル(index-*.fits)をダウンロードする([`index_dl`])
//! - 天体名: Sesame で検索して VizieR の Gaia DR3 で精密化する([`target`])。結果は cache.json に覚える([`cache`])。
//!   ローカルにクロスマッチ表(Gaia DR4)があれば、HIP・TYC・UCAC4・SAO・XZ・ZC の星表番号はそこで検索し、精密化もそこで行う([`gaia_local`])。
//!   IAU の星の固有名は HIP 番号などに置き換えて検索する([`star_names`])
//! - オンライン解析: nova.astrometry.net の API([`nova`])
//!
//! Python 版の基準実装は gui/zahyou_update.py・gui/zahyou_env.py・dev/zahyou_core.py
//! (internet_available / solve_online / resolve_target_name / _cache_*)。gui/ は 7.0.0 の準備でリポジトリから消した
//! (commit 0b73d36(旧タグ v7.0.0-beta.2)のツリーにある。照合値の作り直しは rs/README.md)。
//! どの関数もブロッキング。呼ぶ側(app)がワーカーのスレッドで動かし、`stop` で中止を伝える。
#![forbid(unsafe_code)]

pub mod cache;
pub mod gaia_local;
mod http;
pub mod index_dl;
pub mod nova;
pub mod pyfmt;
pub mod star_names;
pub mod target;
pub mod update;

pub use cache::{
    CachedTarget, cache_path, cached_target, remember_scale, remember_target, remembered_scale,
    rig_key, target_key,
};
pub use gaia_local::{
    CatName, LocalCatalog, LocalStar, PosSource, TableSource, fetch_table, parse_cat_name,
    table_source, table_state,
};
pub use index_dl::{
    FetchOptions, FetchResult, G41_BASE, LITE_BASE, RECOMMENDED_MIN_FOV, SCALE_FOV, SCALE_MB,
    TILES, check_index_file, check_index_file_full, fetch_index, fetch_index_with, fov_arcmin,
    human, index_names, index_url, index_url_for, parse_index_name, plan_size, recommend_scales,
    recommended_scales, remote_sizes, remote_sizes_urls, scale_fov, scale_mb, scales_mb,
    Validator, validate_with_index,
};
pub use nova::{NovaSolution, OnlineRequest, api_key_from_env, solve_online};
pub use star_names::NamedStar;
pub use target::{Resolved, resolve_target, resolve_target_local, resolve_target_name};
pub use update::{
    ApplyOutcome, ReleaseInfo, UpdateCheck, UpdateState, apply_update, check_update,
    cleanup_old_versions, download_update, update_blocked_reason,
};

use std::fmt;
use std::time::Duration;

/// 中止と失敗を分けて返すためのエラー。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NetError {
    /// `stop()` が真を返したので途中でやめた
    Cancelled,
    /// 失敗。画面とログにそのまま出せる 1 行の説明
    Failed(String),
}

impl fmt::Display for NetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NetError::Cancelled => f.write_str(zahyou_i18n::tr("中止しました。", "Stopped.")),
            NetError::Failed(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for NetError {}

/// nova.astrometry.net に本当に届くかを見る(google では意味がない)。
///
/// Python 版と同じく `https://nova.astrometry.net/api/` と `/` を 4 秒ずつ試し、
/// どちらかが 2xx/3xx を返せば真。
pub fn internet_available() -> bool {
    internet_available_at(nova::NOVA_URL, Duration::from_secs(4))
}

/// [`internet_available`] で宛先と待ち時間を指定できるもの(テスト用)。
pub fn internet_available_at(base: &str, timeout: Duration) -> bool {
    let base = base.trim_end_matches('/');
    let agent = http::agent(timeout, true);
    [format!("{base}/api/"), format!("{base}/")]
        .iter()
        .any(|url| agent.get(url).call().is_ok())
}

/// [`internet_available`] で、待つ間も中止を見るもの。中止なら None。
pub fn internet_available_stoppable(stop: &dyn Fn() -> bool) -> Option<bool> {
    match http::run_stoppable(stop, |_| Ok(internet_available())) {
        Ok(b) => Some(b),
        Err(NetError::Cancelled) => None,
        Err(NetError::Failed(_)) => Some(false),
    }
}
