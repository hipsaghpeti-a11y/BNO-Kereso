use crate::engine::SearchEngine;
use crate::models::{AlgorithmKind, SearchOptions, SearchResponse};
use axum::extract::{Query, State};
use axum::response::Html;
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;

#[derive(Deserialize)]
struct SearchParams {
    q: Option<String>,
    algo: Option<String>,
    limit: Option<usize>,
    chapter: Option<String>,
}

#[derive(Serialize)]
struct AlgoInfo {
    id: &'static str,
    name: &'static str,
}

async fn api_search(
    State(engine): State<Arc<SearchEngine>>,
    Query(params): Query<SearchParams>,
) -> Json<SearchResponse> {
    let q = params.q.unwrap_or_default();
    let algo = params
        .algo
        .as_deref()
        .and_then(AlgorithmKind::from_str_loose)
        .unwrap_or(AlgorithmKind::HybridEnsemble);
    let opts = SearchOptions {
        algorithm: algo,
        limit: params.limit.unwrap_or(30).clamp(1, 200),
        chapter_filter: params.chapter.filter(|s| !s.is_empty()),
    };
    Json(engine.search(&q, &opts))
}

async fn api_chapters(State(engine): State<Arc<SearchEngine>>) -> Json<Vec<String>> {
    Json(engine.chapters().to_vec())
}

async fn api_algorithms() -> Json<Vec<AlgoInfo>> {
    let list = AlgorithmKind::ALL
        .iter()
        .map(|a| AlgoInfo {
            id: a.short_id(),
            name: a.display_name(),
        })
        .collect();
    Json(list)
}

async fn index_html() -> Html<&'static str> {
    Html(OFFLINE_HTML)
}

pub async fn run_web_server(engine: Arc<SearchEngine>, port: u16) -> Result<(), String> {
    let app = Router::new()
        .route("/", get(index_html))
        .route("/api/search", get(api_search))
        .route("/api/chapters", get(api_chapters))
        .route("/api/algorithms", get(api_algorithms))
        .with_state(engine);

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    println!("BNO-10 Offline Web UI & REST API elindult: http://{}", addr);
    println!("Leállítás: Ctrl+C");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| format!("Nem sikerült megnyitni a {} portot: {}", port, e))?;
    axum::serve(listener, app)
        .await
        .map_err(|e| format!("Webszerver hiba: {}", e))
}

/// 100% offline, külső CDN-ektől mentes modern HTML/CSS/JS felület.
const OFFLINE_HTML: &str = r#"<!DOCTYPE html>
<html lang="hu">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>BNO-10 Intelligens Kereső (Rust Offline)</title>
<style>
  :root { --bg:#f8fafc; --card:#ffffff; --text:#0f172a; --muted:#64748b; --primary:#0284c7; --primary-dark:#0369a1; --border:#e2e8f0; }
  * { box-sizing: border-box; }
  body { margin:0; font-family: "Segoe UI", system-ui, -apple-system, sans-serif; background:var(--bg); color:var(--text); }
  .hero { background:linear-gradient(135deg, #0284c7, #0369a1); color:#fff; padding:28px 16px 46px; text-align:center; }
  .hero h1 { margin:0 0 6px; font-size:1.7rem; }
  .hero p { margin:0 0 12px; opacity:0.88; font-size:0.95rem; }
  .tags { display:flex; flex-wrap:wrap; justify-content:center; gap:6px; max-width:860px; margin:0 auto; }
  .tags button { background:rgba(255,255,255,0.2); border:none; color:#fff; padding:5px 11px; border-radius:16px; cursor:pointer; font-size:0.84rem; }
  .tags button:hover { background:rgba(255,255,255,0.34); }
  .container { max-width:900px; margin:-26px auto 40px; padding:0 16px; }
  .search-panel { background:#fff; border:2px solid var(--border); border-radius:14px; padding:12px 14px; box-shadow:0 8px 24px rgba(0,0,0,0.06); }
  .search-row { display:flex; gap:8px; align-items:center; }
  .search-row input { flex:1; border:none; outline:none; font-size:1.12rem; padding:8px; }
  .controls { display:flex; flex-wrap:wrap; gap:10px; margin-top:10px; padding-top:10px; border-top:1px solid #f1f5f9; align-items:center; font-size:0.88rem; }
  .controls select { padding:6px 10px; border:1px solid #cbd5e1; border-radius:8px; background:#fff; max-width:300px; }
  .status { margin:12px 4px; font-size:0.88rem; color:#0f766e; display:flex; flex-wrap:wrap; gap:12px; }
  .corr { color:#b45309; font-weight:600; }
  .card { background:var(--card); border:1px solid var(--border); border-radius:12px; padding:14px 16px; margin-bottom:10px; box-shadow:0 2px 6px rgba(0,0,0,0.02); }
  .card-top { display:flex; justify-content:space-between; align-items:center; gap:10px; flex-wrap:wrap; }
  .code { background:#e0f2fe; color:var(--primary-dark); font-family:Consolas, monospace; font-weight:700; font-size:1.05rem; padding:4px 10px; border-radius:7px; }
  .title { font-weight:700; font-size:1.05rem; flex:1; }
  .copy-btn { background:#f1f5f9; border:none; border-radius:7px; padding:6px 12px; color:var(--primary); cursor:pointer; font-weight:600; }
  .copy-btn:hover { background:#e2e8f0; }
  .meta { margin-top:6px; font-size:0.86rem; color:#475569; }
  .latin { font-style:italic; background:#f1f5f9; padding:2px 8px; border-radius:5px; display:inline-block; margin-top:5px; font-size:0.84rem; }
  .syns { margin-top:6px; display:flex; flex-wrap:wrap; gap:5px; }
  .syn { background:#f0fdf4; color:#166534; font-size:0.8rem; padding:2px 8px; border-radius:5px; }
  .reasons { margin-top:7px; display:flex; flex-wrap:wrap; gap:6px; font-size:0.78rem; color:var(--primary); }
  .chapter { margin-top:6px; font-size:0.78rem; color:#94a3b8; }
</style>
</head>
<body>
<div class="hero">
  <h1>BNO-10 Intelligens Kereső (Rust)</h1>
  <p>11 680 hivatalos magyar BNO diagnózis • 12 hibatűrő algoritmus • 100% offline</p>
  <div class="tags">
    <button onclick="setQ('vakbélgyúlladás')">vakbélgyúlladás</button>
    <button onclick="setQ('apendicitisz')">apendicitisz</button>
    <button onclick="setQ('syivroham')">syivroham (QWERTZ)</button>
    <button onclick="setQ('vesegörccsel')">vesegörccsel (rag)</button>
    <button onclick="setQ('K35.8')">K35.8 (WHO fallback)</button>
    <button onclick="setQ('cukorbetegseg')">cukorbetegseg</button>
    <button onclick="setQ('magas vernyomas')">magas vernyomas</button>
  </div>
</div>
<div class="container">
  <div class="search-panel">
    <div class="search-row">
      <input id="q" type="text" placeholder="Betegség, elírt kifejezés, latin név vagy BNO kód…" autofocus>
      <button class="copy-btn" onclick="setQ('')">Törlés</button>
    </div>
    <div class="controls">
      <label>Algoritmus: <select id="algo"></select></label>
      <label>Fejezet: <select id="chapter"><option value="">Minden fejezet</option></select></label>
    </div>
  </div>
  <div id="status" class="status"></div>
  <div id="results"></div>
</div>
<script>
const qEl = document.getElementById('q');
const algoEl = document.getElementById('algo');
const chapEl = document.getElementById('chapter');
const statusEl = document.getElementById('status');
const resEl = document.getElementById('results');

async function init() {
  const [algos, chaps] = await Promise.all([
    fetch('/api/algorithms').then(r => r.json()),
    fetch('/api/chapters').then(r => r.json())
  ]);
  algoEl.innerHTML = algos.map(a => `<option value="${a.id}">${esc(a.name)}</option>`).join('');
  chapEl.innerHTML = '<option value="">Minden fejezet</option>' + chaps.map(c => `<option value="${esc(c)}">${esc(c)}</option>`).join('');
}

function setQ(val) { qEl.value = val; doSearch(); qEl.focus(); }

async function doSearch() {
  const q = qEl.value.trim();
  if (!q) { statusEl.innerHTML = ''; resEl.innerHTML = ''; return; }
  const params = new URLSearchParams({ q, algo: algoEl.value, chapter: chapEl.value, limit: '40' });
  const data = await fetch('/api/search?' + params).then(r => r.json());
  const ms = (data.elapsed_us / 1000).toFixed(3);
  const corr = data.corrections.length
    ? `<span class="corr">Javított elírás: ${data.corrections.map(c => esc(c[0]) + ' → ' + esc(c[1])).join(', ')}</span>`
    : '';
  statusEl.innerHTML = `<span>Találatok: <b>${data.hits.length}</b> • Keresési idő: <b>${data.elapsed_us} µs</b> (${ms} ms) • Jelöltek: ${data.candidates_evaluated}</span>${corr}`;
  resEl.innerHTML = data.hits.map(h => {
    const r = h.record;
    const latin = r.latin_name ? `<div class="latin">Latin: ${esc(r.latin_name)}</div>` : '';
    const desc3 = r.desc3 ? `<div class="meta">Csoport (${esc(r.code3)}): ${esc(r.desc3)}</div>` : '';
    const syns = r.synonyms && r.synonyms.length ? `<div class="syns">${r.synonyms.map(s => `<span class="syn">${esc(s)}</span>`).join('')}</div>` : '';
    const reasons = h.reasons && h.reasons.length ? `<div class="reasons">${h.reasons.slice(0,4).map(x => `<span>[${esc(x.signal)} +${x.contribution.toFixed(1)}: ${esc(x.detail)}]</span>`).join('')}</div>` : '';
    return `<div class="card">
      <div class="card-top">
        <span class="code">${esc(r.display_code)}</span>
        <span class="title">${esc(r.official_name)}</span>
        <button class="copy-btn" onclick="copyCode('${esc(r.display_code)}', this)">Másolás</button>
      </div>
      ${desc3}${latin}${syns}${reasons}
      <div class="chapter">${esc(r.chapter)} • ${esc(r.block)}</div>
    </div>`;
  }).join('');
}

function copyCode(code, btn) {
  navigator.clipboard.writeText(code).then(() => {
    const orig = btn.textContent;
    btn.textContent = '✓ Másolva';
    setTimeout(() => btn.textContent = orig, 1400);
  });
}

function esc(s) { return (s || '').replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c])); }

qEl.addEventListener('input', doSearch);
algoEl.addEventListener('change', doSearch);
chapEl.addEventListener('change', doSearch);
init();
</script>
</body>
</html>
"#;
