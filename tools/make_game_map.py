#!/usr/bin/env python3
"""Render docs/game-map.md and docs/game-map.html from docs/game-map.json.

Input is produced by `cargo run --example map_dump` (freescape-engine).
Everything below is derived from CMEDF/CMLE — no hand-written game facts.
"""
import html
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = json.loads((ROOT / "docs" / "game-map.json").read_text())

TYPE_NAMES = {
    "0": "entrance", "1": "cube", "2": "sensor", "3": "wall",
    "4": "pyramid", "5": "pyramid", "6": "pyramid", "7": "pyramid",
    "8": "pyramid", "9": "pyramid", "10": "polygon", "11": "polygon",
    "12": "polygon", "13": "polygon", "14": "polygon", "15": "group",
}
WIN_AREA = 74


def esc(s):
    return html.escape(str(s), quote=True)


def incoming(areas):
    inc = {a["id"]: [] for a in areas}
    for a in areas:
        for e in a["edges_out"]:
            if e["to"] in inc:
                inc[e["to"]].append((a["id"], e))
    return inc


def summary(areas):
    edges = [e for a in areas for e in a["edges_out"]]
    keys = [k for a in areas for k in a["keys"]]
    sensors = sum(len(a["sensors"]) for a in areas)
    groups = sum(len(a["groups"]) for a in areas)
    return {
        "areas": len(areas),
        "edges": len(edges),
        "unguarded": sum(1 for e in edges if not e["guarded"]),
        "guarded": sum(1 for e in edges if e["guarded"]),
        "keys": len(keys),
        "sensors": sensors,
        "groups": groups,
        "objects": sum(a["objects"] for a in areas),
    }


def area_card(a, inc):
    """Return (md, html) fragments for one area."""
    by_type = " · ".join(
        f"{TYPE_NAMES.get(t, 'type ' + t)} ×{n}" for t, n in sorted(a["by_type"].items(), key=lambda kv: int(kv[0]))
    )
    md = [f"## Areal {a['id']} — {a['name']}", ""]
    md.append(f"- Skala: {a['scale']} · Objekter: {a['objects']} ({by_type}) · Med FCL: {a['fcl_objects']}")
    if a["id"] == WIN_AREA:
        md.append("- **VIND-areal** (Castle Master vindes ved at træde ind her).")
    if a["id"] == DATA["start_area"]:
        md.append(f"- **Start-areal** (entrance {DATA['start_entrance']}).")
    if a["keys"]:
        md.append("- Nøgler: " + ", ".join(f"obj {k['obj']} → nøgle {k['key']}" for k in a["keys"]))
    if a["sensors"]:
        md.append("- Sensorer (type 2): " + ", ".join(f"obj {i}" for i in a["sensors"]))
    if a["groups"]:
        md.append("- Grupper (type 15): " + ", ".join(f"obj {g['id']} ({len(g['children'])} børn)" for g in a["groups"]))
    if a["entrances_local"]:
        md.append("- Lokale entrances: " + ", ".join(f"id {e['id']}" for e in a["entrances_local"]))
    md.append("")
    if a["edges_out"]:
        md.append("### Udgående exits (GOTO)")
        md.append("| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |")
        md.append("|---|---|---|---|---|---|")
        for e in a["edges_out"]:
            md.append(f"| {e['obj']} | {e['condition']} | {e['to']} | {e['entrance']} | {'ja' if e['guarded'] else 'nej'} | `{e['stream']}` |")
        md.append("")
    if inc[a["id"]]:
        md.append("### Indgående exits (hvem kommer hertil)")
        md.append("| Fra areal | Obj | Betingelse | Entrance | Guard |")
        md.append("|---|---|---|---|---|")
        for frm, e in inc[a["id"]]:
            md.append(f"| {frm} | {e['obj']} | {e['condition']} | {e['entrance']} | {'ja' if e['guarded'] else 'nej'} |")
        md.append("")
    if not a["edges_out"] and not inc[a["id"]]:
        md.append("_(Ingen GOTO-edges i dataen.)_\n")

    # HTML
    h = [f'<section class="area" id="area-{a["id"]}">', f"<h2>Areal {a['id']} — {esc(a['name'])}</h2>"]
    badges = []
    if a["id"] == WIN_AREA:
        badges.append('<span class="badge win">VIND</span>')
    if a["id"] == DATA["start_area"]:
        badges.append('<span class="badge start">START</span>')
    h.append(f'<p class="meta">{" ".join(badges)} Skala {a["scale"]} · {a["objects"]} objekter '
             f'({esc(by_type)}) · {a["fcl_objects"]} med FCL</p>')
    facts = []
    if a["keys"]:
        facts.append("Nøgler: " + ", ".join(f"obj {k['obj']} → nøgle {k['key']}" for k in a["keys"]))
    if a["sensors"]:
        facts.append("Sensorer: " + ", ".join(f"obj {i}" for i in a["sensors"]))
    if a["groups"]:
        facts.append("Grupper: " + ", ".join(f"obj {g['id']} ({len(g['children'])} børn)" for g in a["groups"]))
    if a["entrances_local"]:
        facts.append("Lokale entrances: " + ", ".join(f"id {e['id']}" for e in a["entrances_local"]))
    if facts:
        h.append('<ul class="facts">' + "".join(f"<li>{esc(f)}</li>" for f in facts) + "</ul>")
    if a["edges_out"]:
        h.append("<h3>Udgående exits</h3><table><tr><th>Obj</th><th>Betingelse</th><th>→ Areal</th><th>Entrance</th><th>Guard</th><th>FCL-stream</th></tr>")
        for e in a["edges_out"]:
            h.append(f"<tr><td>{e['obj']}</td><td>{esc(e['condition'])}</td>"
                     f'<td><a href="#area-{e["to"]}">{e["to"]}</a></td><td>{e["entrance"]}</td>'
                     f'<td>{esc("ja" if e["guarded"] else "nej")}</td><td class="mono">{esc(e["stream"])}</td></tr>')
        h.append("</table>")
    if inc[a["id"]]:
        h.append("<h3>Indgående exits</h3><table><tr><th>Fra areal</th><th>Obj</th><th>Betingelse</th><th>Entrance</th><th>Guard</th></tr>")
        for frm, e in inc[a["id"]]:
            h.append(f'<tr><td><a href="#area-{frm}">{frm}</a></td><td>{e["obj"]}</td>'
                     f'<td>{esc(e["condition"])}</td><td>{e["entrance"]}</td>'
                     f'<td>{esc("ja" if e["guarded"] else "nej")}</td></tr>')
        h.append("</table>")
    h.append("</section>")
    return "\n".join(md), "\n".join(h)


def main():
    areas = sorted(DATA["areas"], key=lambda a: a["id"])
    inc = incoming(areas)
    s = summary(areas)

    # ── Markdown ──────────────────────────────────────────────────────────
    md = ["# Castle Master — areal-kort (genereret fra CMEDF)", ""]
    md.append("Genereret af `cargo run --example map_dump` + `tools/make_game_map.py` — "
              "direkte fra datafilen, ikke håndskrevet. \"Guard\" = der står en "
              "BETINGELSE (BITNOTEQ/IF…) før GOTO'en i samme FCL-stream, så exit'en "
              "kun fyrer hvis en betingelse holder.")
    md.append("")
    md.append("## Oversigt")
    md.append(f"- Arealer: **{s['areas']}** · Objekter i alt: **{s['objects']}** · GOTO-edges: **{s['edges']}** "
              f"({s['unguarded']} ubetingede, {s['guarded']} guarded) · Nøgle-steder: **{s['keys']}** · "
              f"Sensorer: {s['sensors']} · Grupper: {s['groups']}")
    md.append(f"- Start: areal {DATA['start_area']}, entrance {DATA['start_entrance']} · Vind: areal {WIN_AREA}.")
    md.append("")
    md.append("## Nøgler")
    md.append("| Areal | Obj | Nøgle |")
    md.append("|---|---|---|")
    for a in areas:
        for k in a["keys"]:
            md.append(f"| {a['id']} | {k['obj']} | {k['key']} |")
    md.append("")
    md.append("## Global entrance-pool (areal 255)")
    md.append("Entrances, som GOTO-mål ofte peger på, ligger her — ikke i mål-arealets egen liste.")
    md.append(f"{len(DATA['global_entrances'])} entrances: " +
              ", ".join(f"id {e['id']} @ {e['pos']}" for e in DATA["global_entrances"]) + "\n")
    md.append("## Areal-indeks")
    for a in areas:
        md.append(f"- [Areal {a['id']} — {a['name']}](#areal-{a['id']}---{a['name'].lower().replace(' ', '-')})")
    md.append("")
    for a in areas:
        m, _ = area_card(a, inc)
        md.append(m)
    (ROOT / "docs" / "game-map.md").write_text("\n".join(md), encoding="utf-8")

    # ── HTML ──────────────────────────────────────────────────────────────
    h = ["<!DOCTYPE html>", '<html lang="da"><head><meta charset="utf-8">',
         "<title>Castle Master — areal-kort</title>",
         "<style>body{font-family:system-ui,sans-serif;max-width:1100px;margin:2rem auto;padding:0 1rem}"
         "table{border-collapse:collapse;width:100%;margin:.5rem 0 1rem}"
         "th,td{border:1px solid #bbb;padding:.3rem .5rem;text-align:left;vertical-align:top}"
         "th{background:#eee}.mono{font-family:ui-monospace,monospace;font-size:.82em;word-break:break-word}"
         ".badge{display:inline-block;padding:.1rem .5rem;border-radius:1rem;color:#fff;margin-right:.4rem}"
         ".badge.win{background:#b30000}.badge.start{background:#0a7a2f}"
         ".area{margin-bottom:2.5rem}input{padding:.4rem .6rem;width:20rem;margin:.5rem 0}"
         ".facts{margin:.3rem 0}.hidden{display:none}</style></head><body>",
         "<h1>Castle Master — areal-kort</h1>",
         "<p>Genereret fra CMEDF/CMLE af <code>map_dump</code> + <code>make_game_map.py</code>. "
         "\"Guard\" = en BETINGELSE står før GOTO'en i samme FCL-stream.</p>"]
    h.append(f'<p><b>{s["areas"]}</b> arealer · <b>{s["objects"]}</b> objekter · <b>{s["edges"]}</b> GOTO-edges '
             f'({s["unguarded"]} ubetingede, {s["guarded"]} guarded) · <b>{s["keys"]}</b> nøgle-steder · '
             f'{s["sensors"]} sensorer · {s["groups"]} grupper. Start: areal {DATA["start_area"]} (entrance '
             f'{DATA["start_entrance"]}); vind: areal {WIN_AREA}.</p>')
    h.append('<input id="filter" placeholder="Filtrér arealer (id eller navn)…" oninput="filterAreas(this.value)">')
    h.append('<h2>Nøgler</h2><table><tr><th>Areal</th><th>Obj</th><th>Nøgle</th></tr>')
    for a in areas:
        for k in a["keys"]:
            h.append(f'<tr><td><a href="#area-{a["id"]}">{a["id"]}</a></td><td>{k["obj"]}</td><td>{k["key"]}</td></tr>')
    h.append("</table>")
    h.append(f'<h2>Global entrance-pool (areal 255)</h2><p>{len(DATA["global_entrances"])} entrances: '
             + ", ".join(f"id {e['id']} @ {esc(e['pos'])}" for e in DATA["global_entrances"]) + "</p>")
    h.append('<nav><ul>')
    for a in areas:
        h.append(f'<li><a href="#area-{a["id"]}">Areal {a["id"]} — {esc(a["name"])}</a></li>')
    h.append("</ul></nav>")
    for a in areas:
        _, card = area_card(a, inc)
        h.append(card)
    h.append("""<script>function filterAreas(q){q=q.toLowerCase();document.querySelectorAll('.area').forEach(s=>{
    s.classList.toggle('hidden', !(s.id.includes(q) || s.textContent.toLowerCase().includes(q)));});}</script>""")
    h.append("</body></html>")
    (ROOT / "docs" / "game-map.html").write_text("\n".join(h), encoding="utf-8")
    print(f"wrote docs/game-map.md and docs/game-map.html ({s['areas']} areas, {s['edges']} edges)")


if __name__ == "__main__":
    main()
