# Blokade-crawl og rute-plan (FCL-logik)

Mål: forstå ALLE låste døre/blokader i Castle Master (ikke bare de to, vi
tilfældigvis fandt), verificere at vores engine håndhæver dem, og bevise
med graph traversal, om der findes flere legitime måder at gennemføre
spillet på — eller om den eneste vej er pentacle → hvælv → nøgle 3 → 73.

Baggrund (allerede fundet): blokader er sjældent en guard i GOTO-streamen.
De er **synlighed/destroyed-tilstande**: et exit-objekt er `flags 0xc0`
(usynligt fra start) og bliver kun brugbart, når et andet FCL-sted gør det
synligt (VIS/TOGVIS/RESTORE) — ofte bag en `BITNOTEQ`-kæde på nøgle- eller
pentacle-bits. Eksempel: areal 28 condition block 11 kræver alle 10
pentacle-bits og gør obj 10 synlig; obj 10 åbner dør-samlingen til areal
29 (PENTACLE VAULT); nøgle 3 i hvælvet gør areal 73 obj 3 (exit til 74)
synlig via obj 17. Botten's vind-løb omgik dette via manuel Collided-fyring.

## Faser

### M1 — Engine-audit: kører logikken overhovedet?
- [x] Area/global conditions udføres på Collided/Shot/Timeout
  (`run_area_and_global`, main.rs:3208, kaldt fra 6200/6458/6519).
- [ ] Tjek semantics for de mekanismer, blokaderne bruger: `Activated`-
  fyring for type-13-objekter (pentacles), `INVISQ` (quick-invisible i
  condition blocks), `TOGVIS` på dør-samlinger, `VIS`/`INVIS` på
  GOTO-objekter, `DESTROY`/`RESTORE`, og at usynlige objekter IKKE
  kolliderer/fyrer Collided (ScummVM: `checkCollisions` springer
  `isInvisible()` over — area.cpp:686).
- [ ] Tjek `resetArea`-ækvivalent: synlighed nulstilles til initial-state
  ved hvert arealbesøg (ScummVM area.cpp:200). Gælder det vores?
- Leverance: audit-notat i denne fil med fund pr. mekanisme.

### M2 — Tool 1: `blockade_crawl` (statisk analyse)
Et example (`crates/freescape-engine/examples/blockade_crawl.rs`, første
udkast findes allerede) der udtrækker fra CMEDF:
- Hvert GOTO-objekt med `flags & 0x80` eller `& 0x20` (skjult/destroyed)
  + ALLE unlockere (VIS/TOGVIS/RESTORE-steder i samme areal + area/global
  conditions) med deres `BITNOTEQ`-guards.
- Alle SETBIT/TOGGLEBIT-steder (hvem sætter hvilke bits, under hvilken
  betingelse).
- Inventar over alle area-conditions (33 blokke) og global conditions
  (GBCT): hvad de gør synligt/usynligt og under hvilke guards.
Output: `docs/blockades.md` (+ JSON). Ingen håndskrevne fakta.

### M3 — Tool 2: state-space BFS over (areal, bits)
- Tilstand = `(areal, bits-maske)` (entrance udeladt — geometri).
- Fixed-point-closure pr. areal: et objekt er *brugbart*, hvis det er
  initialt synligt, eller en unlocker-stream fyrer (alle bit-guards
  opfyldte + unlocker-objektet selv brugbart); brugbare SETBIT-steder
  giver bits; brugbare GOTO-steder er edges.
- BFS fra start til areal 74. Rapporterer: nået? hvor mange tilstande,
  hvor mange distincte masks når 74, korteste rute, og hvilke bits der
  er nødvendige på ALLE ruter (dominator-analyse).
- Over-approximation bevidst (geometri ignoreret): finder grafen kun
  én rute, er geometrien ikke skyld i alternativerne; finder den mange,
  skal hver ekstra rute afgøres af geometri eller manglende logik.
- Sammenlign med `plan_to_win` (rent areal-BFS): vis hvilke edges, der
  faktisk er gated, og hvilke "genveje" grafen troede var åbne.

### M4 — Verificering mod runtime
- Kør de fundne ruter gennem engine-headless hvor muligt (f.eks.
  `--bot-complete` efter M5, eller en scriptet playthrough).
- Hvis BFS finder 0 ruter: logikken mangler et sted — find og ret.
- Hvis BFS finder mange ruter: gennemgå hver ekstra rute og afgør
  (geometri umulig? guard overset? engine-bug?) — dokumentér.

### M5 — Bot-fiksen (efterfølger)
- Fjern snydene: manuel Collided-fyring (`bot-push`) og spawn-sanitisation
  (teleport ud af trigger-volumes).
- Botten følger state-space-planen: saml pentacles → åbn vestibule-døren
  → tag nøgle 3 → areal 73 obj 17 → areal 74.
- Vind skal reproduceres 2 gange i træk, headless, exit 0.

## Regler
- Hver færdig fase committes separat; ingen push uden at blive bedt.
- Alle konklusioner skal kunne spores til CMEDF/ScummVM-kilde, ikke til
  gætteri. Først når vi kan vise, at grafen har præcis én legit rute
  (eller at hver ekstra rute er geometrisk umulig), er logikken lukket.
