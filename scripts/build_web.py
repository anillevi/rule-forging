#!/usr/bin/env python3
import base64
import json
import pathlib

root = pathlib.Path("/home/antigravity/anillevi/rule-forging")
wasm_bytes = (root / "docs/engine.wasm").read_bytes()
wasm_b64 = base64.b64encode(wasm_bytes).decode("ascii")

evo_data = json.loads((root / "evolution/all_evolution.json").read_text())
evo_min = json.dumps(evo_data, separators=(",", ":"))

css = (root / "docs/src/styles.css").read_text()
js = (root / "docs/src/app.js").read_text()
tpl = (root / "docs/src/template.html").read_text()

out_html = (
    tpl.replace("/*__INLINE_CSS__*/", css)
    .replace("__WASM_B64_PLACEHOLDER__", wasm_b64)
    .replace("__EVOLUTION_JSON_PLACEHOLDER__", evo_min)
    .replace("/*__INLINE_JS__*/", js)
)

out_path = root / "docs/index.html"
out_path.write_text(out_html, encoding="utf-8")
print(f"Built {out_path} ({len(out_html):,} bytes, Wasm base64={len(wasm_b64):,} chars)")
