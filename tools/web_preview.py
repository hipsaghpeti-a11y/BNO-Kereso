import os
import json
import sqlite3
import unicodedata
import re
from collections import defaultdict
from fastapi import FastAPI, Query
from fastapi.responses import HTMLResponse
import uvicorn

app = FastAPI(title="BNO-10 Intelligens Kereső")

JSON_PATH = os.path.join(os.path.dirname(__file__), "..", "data", "bno_dataset.json")
SQLITE_PATH = os.path.join(os.path.dirname(__file__), "..", "data", "bno.db")

def normalize_text(text: str) -> str:
    if not text:
        return ""
    text = unicodedata.normalize('NFKD', text.lower())
    text = "".join(c for c in text if not unicodedata.combining(c))
    return re.sub(r'[^a-z0-9\s]', ' ', text).strip()

def get_trigrams(text: str) -> set:
    norm = f"  {text} "
    return set(norm[i:i+3] for i in range(len(norm)-2))

def fast_trigram_sim(set_q: set, set_target: set) -> float:
    if not set_q or not set_target:
        return 0.0
    inter = len(set_q & set_target)
    union = len(set_q | set_target)
    return inter / union if union > 0 else 0.0

def levenshtein_distance(s1: str, s2: str) -> int:
    if len(s1) < len(s2):
        return levenshtein_distance(s2, s1)
    if len(s2) == 0:
        return len(s1)
    prev = range(len(s2) + 1)
    for i, c1 in enumerate(s1):
        curr = [i + 1]
        for j, c2 in enumerate(s2):
            ins = prev[j + 1] + 1
            dels = curr[j] + 1
            subs = prev[j] + (c1 != c2)
            curr.append(min(ins, dels, subs))
        prev = curr
    return prev[-1]

# In-memory index
with open(JSON_PATH, 'r', encoding='utf-8') as f:
    RECORDS = json.load(f)

CONN = sqlite3.connect(SQLITE_PATH, check_same_thread=False)
CURSOR = CONN.cursor()

INVERTED_TRIGRAMS = defaultdict(list)
DOC_TRIGRAMS = []
DOC_WORDS = []
NORMALIZED_DOCS = []

for idx, r in enumerate(RECORDS):
    code_norm = normalize_text(r["code"])
    disp_norm = normalize_text(r["display_code"])
    off_norm = normalize_text(r["official_name"])
    lat_norm = normalize_text(r.get("latin_name", ""))
    syns_norm = [normalize_text(s) for s in r.get("synonyms", [])]
    blob_norm = f"{code_norm} {disp_norm} {off_norm} {lat_norm} {' '.join(syns_norm)}"
    
    NORMALIZED_DOCS.append({
        "code": code_norm,
        "display_code": disp_norm,
        "official": off_norm,
        "latin": lat_norm,
        "synonyms": syns_norm,
        "blob": blob_norm
    })
    
    words = set(blob_norm.split())
    DOC_WORDS.append(words)
    
    tris = get_trigrams(blob_norm)
    DOC_TRIGRAMS.append(tris)
    for t in tris:
        INVERTED_TRIGRAMS[t].append(idx)

@app.get("/api/search")
def api_search(q: str = Query(..., min_length=1), limit: int = 30):
    norm_q = normalize_text(q)
    if not norm_q:
        return []
        
    q_tokens = norm_q.split()
    q_trigrams = get_trigrams(norm_q)
    
    # 1. SQLite FTS5 matching
    fts_indices = []
    try:
        match_expr = " AND ".join([f'"{t}"*' for t in q_tokens])
        CURSOR.execute("SELECT rowid FROM bno_fts WHERE bno_fts MATCH ? ORDER BY rank LIMIT 40", (match_expr,))
        fts_indices = [row[0]-1 for row in CURSOR.fetchall()]
    except Exception:
        pass

    # 2. Inverted Trigram & Candidate Filtering
    candidate_counts = defaultdict(int)
    for tri in q_trigrams:
        for doc_id in INVERTED_TRIGRAMS.get(tri, []):
            candidate_counts[doc_id] += 1
            
    top_candidates = sorted(candidate_counts.items(), key=lambda x: x[1], reverse=True)[:200]
    candidate_ids = set([doc_id for doc_id, _ in top_candidates] + fts_indices)
    
    scored = []
    for doc_id in candidate_ids:
        if doc_id >= len(NORMALIZED_DOCS):
            continue
        doc = NORMALIZED_DOCS[doc_id]
        rec = RECORDS[doc_id]
        score = 0.0
        
        # Exact code match
        if norm_q == doc["code"] or norm_q == doc["display_code"]:
            score += 200.0
        elif doc["code"].startswith(norm_q) or doc["display_code"].startswith(norm_q):
            score += 100.0
            
        # Exact phrases
        if norm_q in doc["official"]:
            score += 60.0
        if norm_q in doc["latin"]:
            score += 50.0
        for syn in doc["synonyms"]:
            if norm_q in syn:
                score += 70.0
                
        # Trigram Jaccard
        tri_sim = fast_trigram_sim(q_trigrams, DOC_TRIGRAMS[doc_id])
        score += tri_sim * 45.0
        
        # Token match & typo tolerance
        doc_words_list = DOC_WORDS[doc_id]
        for qt in q_tokens:
            if qt in doc_words_list:
                score += 25.0
            else:
                min_dist = 99
                for dw in doc_words_list:
                    if abs(len(qt) - len(dw)) <= 2:
                        dist = levenshtein_distance(qt, dw)
                        if dist < min_dist:
                            min_dist = dist
                if min_dist == 1:
                    score += 18.0
                elif min_dist == 2 and len(qt) >= 5:
                    score += 10.0
                    
        if doc_id in fts_indices:
            score += 30.0
            
        if score > 5.0:
            scored.append((score, rec))
            
    scored.sort(key=lambda x: x[0], reverse=True)
    return [rec for _, rec in scored[:limit]]

@app.get("/", response_class=HTMLResponse)
def home():
    return """
<!DOCTYPE html>
<html lang="hu">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>BNO Kód Kereső (BNO-10)</title>
    <link href="https://cdn.jsdelivr.net/npm/bootstrap@5.3.3/dist/css/bootstrap.min.css" rel="stylesheet">
    <link href="https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.5.1/css/all.min.css" rel="stylesheet">
    <style>
        body { background-color: #f8fafc; font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif; color: #0f172a; }
        .hero { background: linear-gradient(135deg, #0284c7 0%, #0369a1 100%); color: white; padding: 40px 20px; border-radius: 0 0 24px 24px; margin-bottom: 30px; box-shadow: 0 4px 20px rgba(2,132,199,0.25); }
        .search-box { max-width: 700px; margin: -25px auto 30px auto; background: white; border-radius: 16px; padding: 8px 16px; box-shadow: 0 10px 30px rgba(0,0,0,0.08); display: flex; align-items: center; border: 2px solid #e2e8f0; transition: border-color 0.2s; }
        .search-box:focus-within { border-color: #0284c7; }
        .search-box input { border: none; outline: none; width: 100%; font-size: 1.1rem; padding: 10px 12px; }
        .bno-card { background: white; border-radius: 16px; padding: 20px; margin-bottom: 16px; border: 1px solid #e2e8f0; box-shadow: 0 2px 8px rgba(0,0,0,0.03); transition: transform 0.15s, box-shadow 0.15s; }
        .bno-card:hover { transform: translateY(-2px); box-shadow: 0 6px 18px rgba(0,0,0,0.06); border-color: #cbd5e1; }
        .bno-badge { background-color: #e0f2fe; color: #0369a1; font-weight: 700; font-family: monospace; font-size: 1.15rem; padding: 6px 14px; border-radius: 8px; display: inline-flex; align-items: center; }
        .copy-btn { background: #f1f5f9; border: none; border-radius: 8px; padding: 6px 12px; color: #0284c7; cursor: pointer; transition: background 0.15s; font-size: 0.9rem; }
        .copy-btn:hover { background: #e2e8f0; }
        .latin-tag { background: #f1f5f9; color: #475569; font-size: 0.82rem; padding: 3px 10px; border-radius: 6px; display: inline-block; font-style: italic; }
        .syn-tag { background: #f0fdf4; color: #166534; font-size: 0.82rem; padding: 3px 8px; border-radius: 6px; display: inline-block; margin-right: 6px; margin-top: 4px; }
        .chapter-badge { color: #64748b; font-size: 0.78rem; margin-top: 10px; }
        .quick-tags span { cursor: pointer; background: rgba(255,255,255,0.2); padding: 4px 10px; border-radius: 20px; font-size: 0.85rem; margin: 3px; display: inline-block; }
        .quick-tags span:hover { background: rgba(255,255,255,0.35); }
    </style>
</head>
<body>
    <div class="hero text-center">
        <h2 class="fw-bold mb-2"><i class="fa-solid fa-stethoscope me-2"></i>BNO-10 Kereső</h2>
        <p class="mb-3 opacity-75">11 680 hivatalos magyar BNO diagnózis • Intelligens elírás- és szinonimakezelés</p>
        <div class="quick-tags">
            <span onclick="setQuery('vakbélgyúlladás')">vakbélgyúlladás (elírás)</span>
            <span onclick="setQuery('Appendicitis acuta')">Appendicitis acuta (latin)</span>
            <span onclick="setQuery('szívroham')">szívroham</span>
            <span onclick="setQuery('cukorbetegség')">cukorbetegség</span>
            <span onclick="setQuery('magas vérnyomás')">magas vérnyomás</span>
            <span onclick="setQuery('vesegörcs')">vesegörcs</span>
            <span onclick="setQuery('K35.8')">K35.8</span>
        </div>
    </div>

    <div class="container">
        <div class="search-box">
            <i class="fa-solid fa-magnifying-glass text-primary fs-5 me-2"></i>
            <input type="text" id="searchInput" placeholder="Írj be egy betegséget, tünetet, latin nevet vagy BNO kódot…" autofocus>
            <button id="clearBtn" class="btn btn-sm btn-link text-muted" style="display:none;" onclick="clearSearch()"><i class="fa-solid fa-xmark"></i></button>
        </div>

        <div id="statusInfo" class="text-center text-muted mb-3 fs-6"></div>
        <div id="resultsList" class="mx-auto" style="max-width: 760px;"></div>
    </div>

    <script>
        let searchTimer = null;
        const input = document.getElementById('searchInput');
        const resultsDiv = document.getElementById('resultsList');
        const statusDiv = document.getElementById('statusInfo');
        const clearBtn = document.getElementById('clearBtn');

        input.addEventListener('input', () => {
            clearTimeout(searchTimer);
            const q = input.value.trim();
            clearBtn.style.display = q ? 'block' : 'none';
            if (!q) {
                resultsDiv.innerHTML = '';
                statusDiv.innerHTML = '';
                return;
            }
            searchTimer = setTimeout(() => performSearch(q), 120);
        });

        function setQuery(text) {
            input.value = text;
            input.dispatchEvent(new Event('input'));
        }

        function clearSearch() {
            input.value = '';
            input.dispatchEvent(new Event('input'));
            input.focus();
        }

        async function performSearch(query) {
            statusDiv.innerHTML = '<i class="fa-solid fa-spinner fa-spin me-2"></i>Keresés…';
            const t0 = performance.now();
            try {
                const res = await fetch(`/api/search?q=${encodeURIComponent(query)}`);
                const data = await res.json();
                const elapsed = (performance.now() - t0).toFixed(1);

                if (!data || data.length === 0) {
                    statusDiv.innerHTML = `Nincs találat a következőre: "<strong>${escapeHtml(query)}</strong>"`;
                    resultsDiv.innerHTML = '';
                    return;
                }

                statusDiv.innerHTML = `<strong>${data.length}</strong> találat (${elapsed} ms alatt)`;
                
                resultsDiv.innerHTML = data.map(r => {
                    const synHtml = (r.synonyms && r.synonyms.length > 0) 
                        ? `<div class="mt-2">${r.synonyms.map(s => `<span class="syn-tag">${escapeHtml(s)}</span>`).join('')}</div>`
                        : '';
                    const latinHtml = r.latin_name 
                        ? `<div class="mt-2"><span class="latin-tag"><i class="fa-solid fa-book-medical me-1"></i>Latin: ${escapeHtml(r.latin_name)}</span></div>`
                        : '';

                    return `
                    <div class="bno-card">
                        <div class="d-flex justify-content-between align-items-center mb-2">
                            <span class="bno-badge">${r.display_code}</span>
                            <button class="copy-btn" onclick="copyCode('${r.display_code}', this)">
                                <i class="fa-regular fa-copy me-1"></i>Másolás
                            </button>
                        </div>
                        <h5 class="fw-bold mb-1 text-dark">${escapeHtml(r.official_name)}</h5>
                        ${latinHtml}
                        ${synHtml}
                        <div class="chapter-badge">
                            <i class="fa-solid fa-folder-tree me-1"></i>${escapeHtml(r.chapter)}
                        </div>
                    </div>
                    `;
                }).join('');

            } catch (err) {
                statusDiv.innerHTML = 'Hiba történt a keresés során.';
            }
        }

        function copyCode(code, btn) {
            navigator.clipboard.writeText(code).then(() => {
                const orig = btn.innerHTML;
                btn.innerHTML = '<i class="fa-solid fa-check me-1 text-success"></i>Másolva!';
                setTimeout(() => { btn.innerHTML = orig; }, 1500);
            });
        }

        function escapeHtml(text) {
            if (!text) return '';
            const div = document.createElement('div');
            div.textContent = text;
            return div.innerHTML;
        }
    </script>
</body>
</html>
"""

if __name__ == "__main__":
    print("Starting BNO Web Preview on http://localhost:8000 ...")
    uvicorn.run(app, host="127.0.0.1", port=8000)
