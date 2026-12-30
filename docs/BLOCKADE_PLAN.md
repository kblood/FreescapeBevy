# Blokader, ruter og regler (FCL-logik)

Mål: portens regler skal være originalens, så spillet kun kan gennemføres på
måder, der også virker i Castle Master. Vi skal kunne vise alle blokader, alle
delmål og alle veje til målet, og botten skal vinde med de samme input og
regler som en spiller.

Kilde til reglerne: ScummVM (`../scummvm-src/engines/freescape`) med DOS-grenene
for Castle Master, plus spildata (CMEDF). Ingen påstande uden kilde eller test.

## Kendt kæde
10 pentacles (bit 12–16, 22–26) → areal 28 condition-blok 11 viser obj 10 →
obj 10 åbner dør-samlingen → 28 obj 3 → areal 29 PENTACLE VAULT → nøgle 3 →
areal 73 obj 17 viser obj 3 → areal 74. DOS' eneste vind-kriterium er at være i
areal 74.

**Kæden er ikke nok:** Magisters trone 73:9 spærrer vejen til 73:3. Den forsvinder
først, når mindst 25 af de 26 andre ånder er dræbt, og Magister (73:14) er ramt
43 gange. Se `docs/blockades.md`.

## Rettelse af den første plan
- Synlighed nulstilles **ikke** ved hvert arealbesøg. ScummVM kalder kun
  `resetArea` fra `initGameState` (freescape.cpp:1608), dvs. ved nyt spil. En dør,
  der er åbnet, forbliver åben. Solveren skal derfor huske synlighed.
- Geometrien skal ikke ignoreres. Originalens bevægelse (`EclipseCellMovement`)
  er ren heltalslogik og kan køre i solveren.

## Arkitektur
Reglerne ligger i `freescape-data` (uden Bevy) og bruges af både solver, motor
og bot. Der må ikke være to udgaver af samme regel.

| Modul | Indhold |
|---|---|
| `fcl_vm.rs` | FCL-semantik |
| `cell_movement.rs` | `EclipseCellMovement`: gang, klatring, fald, knusning |
| `rules.rs` | spiltilstand, arealskift, nøgler, aktivering, rækkefølge af conditions |
| `examples/route_solver.rs` | blokader, delmål, ruter → `docs/blockades.*` |

## Faser

### M1 — Regler
Fund i den nuværende motor (læst mod ScummVM; hver rettelse skal have en test):
- [x] Usynlige objekter fyrer COLLIDED, når man går gennem dem. Det kan give
      adgang til 73 obj 3 uden nøgle 3.
- [x] INVISQ/VISQ/RINVIS/RVIS på objekter, der mangler.
- [x] VIS/TOGVIS henter et manglende objekt fra areal 255.
- [x] Global struktur (areal 255, entrance 255) skal have kollision, skud og FCL.
- [x] GOTO-kæde i VM'en ignorerer instruktionernes trigger.
- [x] Efter GOTO kører resten af streamen i det nye areal.
- [x] `printed` tømmes ikke; "no effect" vises oven på den rigtige besked.
- [x] EXECUTE (48) er ikke implementeret (tjek om data bruger den).
- [x] Vind på bit 31 findes ikke i DOS.
- [x] Bevægelse: spilleren er 0,9 m bred hos os, næsten et punkt i originalen.
      Klatring 1 × scale celler, fald 2 × scale celler, faldskade, knusning.
- [x] Aktivering: afstand < 300 enheder, objekter > 5 × scale celler afvises.

### M2 — Blokader
Alle skjulte/ødelagte objekter og alle steder, der låser dem op, med guards,
trigger og hvilket areal. Genereret fra data: `docs/blockades.md`, `.json`, `.html`.

### M3 — Ruter
- Tilstand: areal, position, bits, variable, synlighed.
- Geometrisk rækkevidde beregnes med de rigtige bevægelsesregler.
- Rækkefølgen af pentacles giver alene 10! ruter. "Alle ruter" opgøres derfor
  som: hvilke delmål er nødvendige (målet kan ikke nås uden dem), hvilke har
  alternativer, og hvilke rækkefølger er tvungne.
- Resultat: mindst én konkret rute, som kan afspilles.

### M4 — Verificering
- Afspil ruten i motoren headless.
- Hver genvej uden om et forventet delmål forklares: originalens data tillader
  den, eller vi mangler en regel.

### M5 — Bot
- Væk med manuel COLLIDED-fyring, flytning væk fra triggere og teleport ud af
  vægge.
- Botten følger ruten med normale input. Den skal vinde to gange i træk,
  headless, exit 0.

## Status (2026-12-30): M1–M5 er lavet
- M1: reglerne er `freescape_data::rules`; motoren har ingen egne (AGENTS.md, "One set of rules").
  Én bevidst afvigelse fra ScummVM: `CellMovement::keep_out`. Originalens kode lader spilleren
  glide gennem en væg ved at gå næsten langs med den, og så kan spillet vindes uden pentacles.
- M2 og M3: `docs/blockades.*`. To væsentligt forskellige veje: den normale og lemmen 1:59.
- M4 og M5: `--headless crates/freescape-data/tests/route_prince.txt` (og `route_hatch.txt`) vinder
  med tastetryk, mus og pind alene; to gange i træk med ens log, exit 0. Botten afspiller en
  færdig rute. Den finder ikke selv vej i motoren.

Mangler:
- Tabellerne over låse og alternativer (`gates`, `ways`, `recheck`) er målt før `keep_out` og kan
  indeholde veje gennem en væg. De skal køres om (timer). 62 rækker er "ikke afgjort".
- Motoren har ingen prinsesse; hendes rute er kun afspillet i reglerne.
- Intet er prøvet i det originale DOS-spil eller side om side med ScummVM.

## Regler for arbejdet
- Hver fase committes separat; ingen push uden at blive bedt.
- FreescapeBlood kopierer funktioner fra `main.rs` ved navn (`tools/rust-dump`).
  Når reglerne ændres her, skal den port følge med, før dens parity-test passer.
