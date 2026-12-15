//! IAU の星の固有名から座標を引く流れを、テスト用のサーバーで確かめる。
mod common;

use common::*;
use zahyou_net::{star_names, target};

fn logger() -> (std::sync::Arc<std::sync::Mutex<Vec<String>>>, impl Fn(&str)) {
    let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let l2 = log.clone();
    (log, move |m: &str| l2.lock().unwrap().push(m.to_string()))
}

/// 表記の揺れ(大文字・全角・空白・ハイフン・アポストロフィ・ダイアクリティカルマークの有無)をそろえて同じ星を返す。
#[test]
fn spellings() {
    for (input, want) in [
        ("Sirius", "Sirius"),
        ("SIRIUS", "Sirius"),
        ("ｓｉｒｉｕｓ", "Sirius"),
        ("  sirius ", "Sirius"),
        ("Barnards Star", "Barnard's Star"),
        ("barnard's star", "Barnard's Star"),
        ("Rigil Kent-aurus", "Rigil Kentaurus"),
        ("RigilKentaurus", "Rigil Kentaurus"),
        ("Mönch", "Monch"),
        ("Monch", "Monch"),
        ("Tupã", "Tupa"),
        ("Añañuca", "Ananuca"),
        ("Batsũ̀", "Batsu"),
        ("Shugi-Enmesharra", "Shugi-Enmesharra"),
        ("Shugi Enmesharra", "Shugi-Enmesharra"),
        ("Sterope", "Asterope"),
        ("Unurgunite", "Nganurganity"),
    ] {
        assert_eq!(star_names::find(input).map(|s| s.name), Some(want), "{input}");
    }
    for input in ["", "alf CMa", "HIP 32349", "Sirius B", "シリウス"] {
        assert_eq!(star_names::find(input), None, "{input}");
    }
    assert!(star_names::ambiguous_keys().is_empty(), "{:?}", star_names::ambiguous_keys());
}

/// 問い合わせる名前: HIP 番号があれば HIP、無ければ SIMBAD での名前。連星の成分で HIP を分けているときは成分を付ける。
#[test]
fn query_names() {
    let q = |n: &str| star_names::find(n).unwrap().query();
    assert_eq!(q("Sirius"), "HIP 32349");
    assert_eq!(q("Absolutno"), "XO-5");
    assert_eq!(q("Izar"), "HIP 72105");
    assert_eq!(q("Pulcherrima"), "* eps Boo B");
    let s = star_names::find("Sirius").unwrap();
    assert_eq!(s.describe(), "Sirius(α CMa A、HIP 32349)");
    assert!((s.ra - 101.287155).abs() < 1e-6 && (s.dec + 16.716116).abs() < 1e-6);
    assert_eq!(star_names::find("tupa").unwrap().describe(), "Tupã(HD 108147、HIP 60644)");
}

/// オンライン: 固有名は HIP 番号(無ければ SIMBAD での名前)で Sesame に問い合わせ、入力した名前のまま覚える。
#[test]
fn online_queries_hip() {
    let d = temp_dir("star-names-online");
    let cache = d.join("cache.json");
    let srv = TestServer::start(|req: &Req| {
        if req.path.contains("SNV") {
            Resp::new(200, "%J 101.287155 -16.716116 = 06:45:08.92 -16:42:58.0\n")
        } else {
            Resp::new(404, "<html>unavailable</html>")
        }
    });
    let base = format!("{}/sesame/", srv.url());
    let viz = format!("{}/viz", srv.url());
    let (log, lg) = logger();
    let r = target::resolve_target_with("ｓｉｒｉｕｓ", true, &cache, None, &[base.as_str()], &[viz.as_str()], &lg).unwrap();
    assert!((r.ra - 101.287155).abs() < 1e-6, "{r:?}");
    let reqs = srv.requests();
    assert!(reqs.iter().any(|q| q.path.contains("SNV?HIP%2032349")), "{:?}", reqs.iter().map(|q| &q.path).collect::<Vec<_>>());
    assert!(log.lock().unwrap().iter().any(|m| m.contains("IAU の星の固有名 Sirius(α CMa A、HIP 32349)")));
    // 入力した名前で覚えている
    let c = zahyou_net::cache::load_cache_at(&cache);
    assert!(zahyou_net::cache::lookup_target(&c, "ｓｉｒｉｕｓ").is_some());
    // HIP の無い星は SIMBAD での名前で
    let _ = target::resolve_target_with("absolutno", true, &cache, None, &[base.as_str()], &[viz.as_str()], &lg).unwrap();
    assert!(srv.requests().iter().any(|q| q.path.contains("SNV?XO-5")));
}

/// オフラインで覚えた座標も無ければ、固有名の一覧の座標(J2000)を使う。固有名でない名前は今までどおり失敗する。
#[test]
fn offline_uses_list() {
    let d = temp_dir("star-names-offline");
    let cache = d.join("cache.json");
    let (log, lg) = logger();
    let r = target::resolve_target_with("Vega", false, &cache, None, &[], &[], &lg).unwrap();
    assert!((r.ra - 279.234735).abs() < 1e-6 && (r.dec - 38.783689).abs() < 1e-6, "{r:?}");
    assert!(r.note.contains("IAU の星の固有名の一覧の座標"), "{}", r.note);
    assert!(!r.from_cache);
    assert!(log.lock().unwrap().iter().any(|m| m.contains("IAU の星の固有名の一覧の座標を使います")));
    assert!(target::resolve_target_with("Not A Star Name", false, &cache, None, &[], &[], &lg).unwrap_err().contains("オフライン"));
}

/// オンラインでも Sesame が答えなければ(覚えた座標も無ければ)、固有名の一覧の座標を使う。
#[test]
fn sesame_down_uses_list() {
    let d = temp_dir("star-names-sesame-down");
    let cache = d.join("cache.json");
    let srv = TestServer::start(|_: &Req| Resp::new(500, "down"));
    let base = format!("{}/sesame/", srv.url());
    let (_log, lg) = logger();
    let r = target::resolve_target_with("Absolutno", true, &cache, None, &[base.as_str()], &[], &lg).unwrap();
    assert!((r.ra - 116.716506).abs() < 1e-6, "{r:?}");
    assert!(r.note.contains("IAU の星の固有名の一覧の座標"), "{}", r.note);
}
