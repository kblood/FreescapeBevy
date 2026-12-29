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
- [ ] Usynlige objekter fyrer COLLIDED, når man går gennem dem. Det kan give
      adgang til 73 obj 3 uden nøgle 3.
- [ ] INVISQ/VISQ/RINVIS/RVIS på objekter, der mangler.
- [ ] VIS/TOGVIS henter et manglende objekt fra areal 255.
- [ ] Global struktur (areal 255, entrance 255) skal have kollision, skud og FCL.
- [ ] GOTO-kæde i VM'en ignorerer instruktionernes trigger.
- [ ] Efter GOTO kører resten af streamen i det nye areal.
- [ ] `printed` tømmes ikke; "no effect" vises oven på den rigtige besked.
- [ ] EXECUTE (48) er ikke implementeret (tjek om data bruger den).
- [ ] Vind på bit 31 findes ikke i DOS.
- [ ] Bevægelse: spilleren er 0,9 m bred hos os, næsten et punkt i originalen.
      Klatring 1 × scale celler, fald 2 × scale celler, faldskade, knusning.
- [ ] Aktivering: afstand < 300 enheder, objekter > 5 × scale celler afvises.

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

## Regler for arbejdet
- Hver fase committes separat; ingen push uden at blive bedt.
- FreescapeBlood kopierer funktioner fra `main.rs` ved navn (`tools/rust-dump`).
  Når reglerne ændres her, skal den port følge med, før dens parity-test passer.
