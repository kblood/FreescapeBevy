# Castle Master — areal-kort (genereret fra CMEDF)

Genereret af `cargo run --example map_dump` + `tools/make_game_map.py` — direkte fra datafilen, ikke håndskrevet. "Guard" = der står en BETINGELSE (BITNOTEQ/IF…) før GOTO'en i samme FCL-stream, så exit'en kun fyrer hvis en betingelse holder.

## Oversigt
- Arealer: **104** · Objekter i alt: **2533** · GOTO-edges: **558** (310 ubetingede, 248 guarded) · Nøgle-steder: **24** · Sensorer: 27 · Grupper: 33
- Start: areal 1, entrance 26 · Vind: areal 74.

## Nøgler
| Areal | Obj | Nøgle |
|---|---|---|
| 1 | 55 | 1 |
| 1 | 55 | 2 |
| 1 | 55 | 3 |
| 1 | 55 | 4 |
| 1 | 55 | 5 |
| 1 | 55 | 6 |
| 1 | 55 | 7 |
| 1 | 55 | 8 |
| 1 | 55 | 9 |
| 1 | 55 | 10 |
| 2 | 11 | 4 |
| 2 | 11 | 10 |
| 2 | 56 | 1 |
| 2 | 56 | 2 |
| 3 | 31 | 8 |
| 4 | 14 | 2 |
| 4 | 14 | 1 |
| 5 | 18 | 7 |
| 17 | 29 | 9 |
| 22 | 37 | 5 |
| 28 | 11 | 10 |
| 28 | 11 | 4 |
| 29 | 2 | 3 |
| 45 | 35 | 6 |

## Global entrance-pool (areal 255)
Entrances, som GOTO-mål ofte peger på, ligger her — ikke i mål-arealets egen liste.
11 entrances: id 227 @ [55, 2, 3], id 228 @ [3, 42, 16], id 229 @ [79, 2, 16], id 230 @ [7, 42, 3], id 242 @ [61, 2, 10], id 134 @ [4, 2, 5], id 135 @ [122, 2, 5], id 136 @ [63, 2, 122], id 137 @ [65, 2, 92], id 138 @ [65, 51, 92], id 139 @ [52, 25, 97]

## Areal-indeks
- [Areal 1 —  PRESS ANY KEY ](#areal-1----press-any-key-)
- [Areal 2 —   ROCK TRAVEL  ](#areal-2-----rock-travel--)
- [Areal 3 —  NORTH PASSAGE ](#areal-3----north-passage-)
- [Areal 4 —   OVERPOWERED  ](#areal-4-----overpowered--)
- [Areal 5 —  YOU COLLAPSE  ](#areal-5----you-collapse--)
- [Areal 6 — PENTACLE FOUND ](#areal-6---pentacle-found-)
- [Areal 7 — REVITALISATION ](#areal-7---revitalisation-)
- [Areal 8 —   FATAL FALL   ](#areal-8-----fatal-fall---)
- [Areal 9 —    NO EFFECT   ](#areal-9------no-effect---)
- [Areal 10 —  YOU DID IT !  ](#areal-10----you-did-it-!--)
- [Areal 11 —     CRUSHED    ](#areal-11-------crushed----)
- [Areal 12 —    NO ENTRY    ](#areal-12------no-entry----)
- [Areal 13 —  CASTLE MASTER ](#areal-13----castle-master-)
- [Areal 14 —  RUN SELECTED  ](#areal-14----run-selected--)
- [Areal 15 —  OUT OF REACH  ](#areal-15----out-of-reach--)
- [Areal 16 —   WAY BLOCKED  ](#areal-16-----way-blocked--)
- [Areal 17 —    OOOOFFF!    ](#areal-17------oooofff!----)
- [Areal 18 — GLUG GLUG GLUG ](#areal-18---glug-glug-glug-)
- [Areal 19 —    TOO WEAK    ](#areal-19------too-weak----)
- [Areal 20 —   WILDERNESS   ](#areal-20-----wilderness---)
- [Areal 21 — CRAWL SELECTED ](#areal-21---crawl-selected-)
- [Areal 22 —  WALK SELECTED ](#areal-22----walk-selected-)
- [Areal 23 —     CRUSHED    ](#areal-23-------crushed----)
- [Areal 24 —     CRUSHED    ](#areal-24-------crushed----)
- [Areal 25 —  AAAAAARRRGH!  ](#areal-25----aaaaaarrrgh!--)
- [Areal 26 —  KEY COLLECTED ](#areal-26----key-collected-)
- [Areal 27 —  NO KEYS FOUND ](#areal-27----no-keys-found-)
- [Areal 28 — NEED RIGHT KEY ](#areal-28---need-right-key-)
- [Areal 29 —  HIGH SPIRITS  ](#areal-29----high-spirits--)
- [Areal 30 —   RIGHT LEDGE  ](#areal-30-----right-ledge--)
- [Areal 31 —  WIZARD'S HUT  ](#areal-31----wizard's-hut--)
- [Areal 32 — A POTION FOR...](#areal-32---a-potion-for...)
- [Areal 33 —  CASTLE MASTER ](#areal-33----castle-master-)
- [Areal 34 —    NO ENTRY    ](#areal-34------no-entry----)
- [Areal 35 —   FATAL FALL   ](#areal-35-----fatal-fall---)
- [Areal 36 —    NO EFFECT   ](#areal-36------no-effect---)
- [Areal 37 —  YOU DID IT !  ](#areal-37----you-did-it-!--)
- [Areal 38 —   WAY BLOCKED  ](#areal-38-----way-blocked--)
- [Areal 39 —  OUT OF REACH  ](#areal-39----out-of-reach--)
- [Areal 40 —   DOOR TO...   ](#areal-40-----door-to...---)
- [Areal 41 —    BRILLIANT   ](#areal-41------brilliant---)
- [Areal 42 — CHOMP CHOMP AHH](#areal-42---chomp-chomp-ahh)
- [Areal 43 —  DRAGON'S LAIR ](#areal-43----dragon's-lair-)
- [Areal 44 — IGOR'S CHAMBER ](#areal-44---igor's-chamber-)
- [Areal 45 —   LEFT ATRIUM  ](#areal-45-----left-atrium--)
- [Areal 46 —  WEST PASSAGE  ](#areal-46----west-passage--)
- [Areal 47 —     STABLES    ](#areal-47-------stables----)
- [Areal 48 —    STAIRWELL   ](#areal-48------stairwell---)
- [Areal 49 —  CASTLE MASTER ](#areal-49----castle-master-)
- [Areal 50 —    NO ENTRY    ](#areal-50------no-entry----)
- [Areal 51 —   FATAL FALL   ](#areal-51-----fatal-fall---)
- [Areal 52 —    NO EFFECT   ](#areal-52------no-effect---)
- [Areal 53 —  YOU DID IT !  ](#areal-53----you-did-it-!--)
- [Areal 54 —   WAY BLOCKED  ](#areal-54-----way-blocked--)
- [Areal 55 —  OUT OF REACH  ](#areal-55----out-of-reach--)
- [Areal 56 — NOT ENOUGH ROOM](#areal-56---not-enough-room)
- [Areal 57 —  S.EAST TOWER  ](#areal-57----s.east-tower--)
- [Areal 58 —  S.WEST TOWER  ](#areal-58----s.west-tower--)
- [Areal 59 —  N.WEST TOWER  ](#areal-59----n.west-tower--)
- [Areal 60 — THE DOOR OPENS ](#areal-60---the-door-opens-)
- [Areal 61 — THE DOOR CLOSES](#areal-61---the-door-closes)
- [Areal 62 —      CLICK     ](#areal-62--------click-----)
- [Areal 63 — YOU HEAR A CRY ](#areal-63---you-hear-a-cry-)
- [Areal 64 —  SOUTH PASSAGE ](#areal-64----south-passage-)
- [Areal 65 —  CASTLE MASTER ](#areal-65----castle-master-)
- [Areal 66 —    NO ENTRY    ](#areal-66------no-entry----)
- [Areal 67 —   FATAL FALL   ](#areal-67-----fatal-fall---)
- [Areal 68 —  YOU DID IT !  ](#areal-68----you-did-it-!--)
- [Areal 69 —   WAY BLOCKED  ](#areal-69-----way-blocked--)
- [Areal 70 —  OUT OF REACH  ](#areal-70----out-of-reach--)
- [Areal 71 — NOT ENOUGH ROOM](#areal-71---not-enough-room)
- [Areal 72 —    NO EFFECT   ](#areal-72------no-effect---)
- [Areal 73 — HELP ME HELP ME](#areal-73---help-me-help-me)
- [Areal 74 — SHOWS LEVEL NO.](#areal-74---shows-level-no.)
- [Areal 75 —  BOLTED INSIDE ](#areal-75----bolted-inside-)
- [Areal 76 —  YOU DID IT !  ](#areal-76----you-did-it-!--)
- [Areal 77 —  EAST PASSAGE  ](#areal-77----east-passage--)
- [Areal 78 —      OUCH!     ](#areal-78--------ouch!-----)
- [Areal 80 —    YURRGGHH!   ](#areal-80------yurrgghh!---)
- [Areal 81 —    YURRGGHH!   ](#areal-81------yurrgghh!---)
- [Areal 82 —    YURRGGHH!   ](#areal-82------yurrgghh!---)
- [Areal 83 —     GRANARY    ](#areal-83-------granary----)
- [Areal 84 —    STRENGTH    ](#areal-84------strength----)
- [Areal 85 —  N.EAST TOWER  ](#areal-85----n.east-tower--)
- [Areal 86 —  N.EAST TOWER  ](#areal-86----n.east-tower--)
- [Areal 87 —  N.EAST TOWER  ](#areal-87----n.east-tower--)
- [Areal 88 —  N.EAST TOWER  ](#areal-88----n.east-tower--)
- [Areal 89 —  N.EAST TOWER  ](#areal-89----n.east-tower--)
- [Areal 90 —  N.EAST TOWER  ](#areal-90----n.east-tower--)
- [Areal 91 —  N.EAST TOWER  ](#areal-91----n.east-tower--)
- [Areal 92 —  N.EAST TOWER  ](#areal-92----n.east-tower--)
- [Areal 93 —    STRENGTH    ](#areal-93------strength----)
- [Areal 94 —    STRENGTH    ](#areal-94------strength----)
- [Areal 95 —    STRENGTH    ](#areal-95------strength----)
- [Areal 96 —    STRENGTH    ](#areal-96------strength----)
- [Areal 97 —    HOSPITAL    ](#areal-97------hospital----)
- [Areal 98 —  RIGHT ATRIUM  ](#areal-98----right-atrium--)
- [Areal 99 —    HOT BATHS   ](#areal-99------hot-baths---)
- [Areal 100 — VAULT VESTIBULE](#areal-100---vault-vestibule)
- [Areal 101 — PENTACLE VAULT ](#areal-101---pentacle-vault-)
- [Areal 102 —   LEFT LEDGE   ](#areal-102-----left-ledge---)
- [Areal 103 —   CURING ROOM  ](#areal-103-----curing-room--)
- [Areal 104 —  WIZARD'S HUT  ](#areal-104----wizard's-hut--)
- [Areal 255 —     LIBRARY    ](#areal-255-------library----)

## Areal 1 —  PRESS ANY KEY 

- Skala: 1 · Objekter: 60 (entrance ×10 · cube ×12 · wall ×19 · pyramid ×5 · pyramid ×2 · polygon ×2 · polygon ×4 · polygon ×2 · group ×4) · Med FCL: 18
- **Start-areal** (entrance 26).
- Nøgler: obj 55 → nøgle 1, obj 55 → nøgle 2, obj 55 → nøgle 3, obj 55 → nøgle 4, obj 55 → nøgle 5, obj 55 → nøgle 6, obj 55 → nøgle 7, obj 55 → nøgle 8, obj 55 → nøgle 9, obj 55 → nøgle 10
- Grupper (type 15): obj 44 (1 børn), obj 45 (1 børn), obj 47 (1 børn), obj 49 (1 børn)
- Lokale entrances: id 6, id 1, id 26, id 18, id 42, id 32, id 33, id 34, id 58, id 27

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 3 | Collided | 1 | 42 | nej | `SOUND[Collided 19,0] GOTO[Collided 1,42] REDRAW[Collided 0,0] PRINT[Collided 16,0] DELAY[Collided 25,0] PRINT[Collided 25,0] DELAY[Collided 100,0] ADDVAR[Collided 29,-128] BITNOTEQ[Shot 32,1] PRINT[Shot 8,0]` |
| 24 | Collided | 4 | 2 | nej | `GOTO[Collided 4,2] CLEARBIT[Collided 11,0] BITNOTEQ[Shot 30,1] GOTO[Shot 4,2]` |
| 24 | Shot | 4 | 2 | ja | `GOTO[Collided 4,2] CLEARBIT[Collided 11,0] BITNOTEQ[Shot 30,1] GOTO[Shot 4,2]` |
| 28 | Shot | 1 | 32 | ja | `SYNCSND[Shot 3,0] TOGVIS[Shot 20,29] TOGVIS[Shot 16,0] TOGVIS[Shot 19,0] TOGVIS[Shot 21,0] TOGVIS[Shot 22,0] BITNOTEQ[Shot 17,1] GOTO[Shot 1,32] REDRAW[Shot 0,0] GOTO[Shot 1,33] REDRAW[Shot 0,0] GOTO[Shot 1,34] REDRAW[Shot 0,0] GOTO[Shot 2,23] REDRAW[Shot 0,0] GOTO[Shot 2,54] REDRAW[Shot 0,0] GOTO[Shot 2,55] REDRAW[Shot 0,0] PRINT[Shot 22,0] SOUND[Shot 9,0] INVIS[Shot 1,28]` |
| 28 | Shot | 1 | 33 | ja | `SYNCSND[Shot 3,0] TOGVIS[Shot 20,29] TOGVIS[Shot 16,0] TOGVIS[Shot 19,0] TOGVIS[Shot 21,0] TOGVIS[Shot 22,0] BITNOTEQ[Shot 17,1] GOTO[Shot 1,32] REDRAW[Shot 0,0] GOTO[Shot 1,33] REDRAW[Shot 0,0] GOTO[Shot 1,34] REDRAW[Shot 0,0] GOTO[Shot 2,23] REDRAW[Shot 0,0] GOTO[Shot 2,54] REDRAW[Shot 0,0] GOTO[Shot 2,55] REDRAW[Shot 0,0] PRINT[Shot 22,0] SOUND[Shot 9,0] INVIS[Shot 1,28]` |
| 28 | Shot | 1 | 34 | ja | `SYNCSND[Shot 3,0] TOGVIS[Shot 20,29] TOGVIS[Shot 16,0] TOGVIS[Shot 19,0] TOGVIS[Shot 21,0] TOGVIS[Shot 22,0] BITNOTEQ[Shot 17,1] GOTO[Shot 1,32] REDRAW[Shot 0,0] GOTO[Shot 1,33] REDRAW[Shot 0,0] GOTO[Shot 1,34] REDRAW[Shot 0,0] GOTO[Shot 2,23] REDRAW[Shot 0,0] GOTO[Shot 2,54] REDRAW[Shot 0,0] GOTO[Shot 2,55] REDRAW[Shot 0,0] PRINT[Shot 22,0] SOUND[Shot 9,0] INVIS[Shot 1,28]` |
| 28 | Shot | 2 | 23 | ja | `SYNCSND[Shot 3,0] TOGVIS[Shot 20,29] TOGVIS[Shot 16,0] TOGVIS[Shot 19,0] TOGVIS[Shot 21,0] TOGVIS[Shot 22,0] BITNOTEQ[Shot 17,1] GOTO[Shot 1,32] REDRAW[Shot 0,0] GOTO[Shot 1,33] REDRAW[Shot 0,0] GOTO[Shot 1,34] REDRAW[Shot 0,0] GOTO[Shot 2,23] REDRAW[Shot 0,0] GOTO[Shot 2,54] REDRAW[Shot 0,0] GOTO[Shot 2,55] REDRAW[Shot 0,0] PRINT[Shot 22,0] SOUND[Shot 9,0] INVIS[Shot 1,28]` |
| 28 | Shot | 2 | 54 | ja | `SYNCSND[Shot 3,0] TOGVIS[Shot 20,29] TOGVIS[Shot 16,0] TOGVIS[Shot 19,0] TOGVIS[Shot 21,0] TOGVIS[Shot 22,0] BITNOTEQ[Shot 17,1] GOTO[Shot 1,32] REDRAW[Shot 0,0] GOTO[Shot 1,33] REDRAW[Shot 0,0] GOTO[Shot 1,34] REDRAW[Shot 0,0] GOTO[Shot 2,23] REDRAW[Shot 0,0] GOTO[Shot 2,54] REDRAW[Shot 0,0] GOTO[Shot 2,55] REDRAW[Shot 0,0] PRINT[Shot 22,0] SOUND[Shot 9,0] INVIS[Shot 1,28]` |
| 28 | Shot | 2 | 55 | ja | `SYNCSND[Shot 3,0] TOGVIS[Shot 20,29] TOGVIS[Shot 16,0] TOGVIS[Shot 19,0] TOGVIS[Shot 21,0] TOGVIS[Shot 22,0] BITNOTEQ[Shot 17,1] GOTO[Shot 1,32] REDRAW[Shot 0,0] GOTO[Shot 1,33] REDRAW[Shot 0,0] GOTO[Shot 1,34] REDRAW[Shot 0,0] GOTO[Shot 2,23] REDRAW[Shot 0,0] GOTO[Shot 2,54] REDRAW[Shot 0,0] GOTO[Shot 2,55] REDRAW[Shot 0,0] PRINT[Shot 22,0] SOUND[Shot 9,0] INVIS[Shot 1,28]` |
| 2 | Collided | 20 | 14 | nej | `GOTO[Collided 20,14] INVISQ[Shot 19,0] BITNOTEQ[Shot 30,1] GOTO[Shot 20,14] CLEARBIT[Collided 17,0]` |
| 2 | Shot | 20 | 14 | ja | `GOTO[Collided 20,14] INVISQ[Shot 19,0] BITNOTEQ[Shot 30,1] GOTO[Shot 20,14] CLEARBIT[Collided 17,0]` |
| 30 | Collided | 43 | 6 | nej | `GOTO[Collided 43,6] BITNOTEQ[Shot 30,1] GOTO[Shot 43,6]` |
| 30 | Shot | 43 | 6 | ja | `GOTO[Collided 43,6] BITNOTEQ[Shot 30,1] GOTO[Shot 43,6]` |
| 50 | Shot | 67 | 1 | nej | `GOTO[Shot 67,1]` |
| 54 | Collided | 96 | 139 | nej | `GOTO[Collided 96,139]` |
| 37 | Shot | 65 | 1 | nej | `PRINT[Shot 38,0] SETBIT[Shot 29,0] GOTO[Shot 65,1]` |
| 60 | Shot | 76 | 1 | nej | `GOTO[Shot 76,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 1 | 3 | Collided | 42 | nej |
| 1 | 28 | Shot | 32 | ja |
| 1 | 28 | Shot | 33 | ja |
| 1 | 28 | Shot | 34 | ja |
| 4 | 1 | Collided | 27 | nej |
| 4 | 1 | Shot | 27 | ja |
| 5 | 2 | Collided | 26 | nej |
| 20 | 9 | Collided | 18 | nej |
| 20 | 9 | Shot | 18 | ja |
| 23 | 2 | Collided | 26 | nej |
| 43 | 38 | Collided | 58 | nej |

## Areal 2 —   ROCK TRAVEL  

- Skala: 2 · Objekter: 59 (entrance ×15 · cube ×14 · sensor ×1 · wall ×11 · pyramid ×6 · pyramid ×1 · polygon ×6 · polygon ×2 · polygon ×1 · polygon ×1 · group ×1) · Med FCL: 18
- Nøgler: obj 11 → nøgle 4, obj 11 → nøgle 10, obj 56 → nøgle 1, obj 56 → nøgle 2
- Sensorer (type 2): obj 51
- Grupper (type 15): obj 50 (1 børn)
- Lokale entrances: id 255, id 7, id 37, id 38, id 39, id 42, id 44, id 45, id 47, id 23, id 54, id 55, id 17, id 53, id 48

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 11 | Collided | 93 | 139 | ja | `BITNOTEQ[Activated 19,0] BITNOTEQ[Activated 32,0] SETVAR[Activated 32,4] ELSE[Activated 0,0] SETVAR[Activated 32,10] ENDIF[Activated 0,0] SOUND[Activated 21,0] PRINT[Activated 17,0] SETBIT[Activated 19,0] ADDVAR[Activated 61,80000] GOTO[Collided 93,139] BITNOTEQ[Shot 30,1] GOTO[Shot 93,139]` |
| 11 | Shot | 93 | 139 | ja | `BITNOTEQ[Activated 19,0] BITNOTEQ[Activated 32,0] SETVAR[Activated 32,4] ELSE[Activated 0,0] SETVAR[Activated 32,10] ENDIF[Activated 0,0] SOUND[Activated 21,0] PRINT[Activated 17,0] SETBIT[Activated 19,0] ADDVAR[Activated 61,80000] GOTO[Collided 93,139] BITNOTEQ[Shot 30,1] GOTO[Shot 93,139]` |
| 16 | Collided | 8 | 10 | nej | `GOTO[Collided 8,10] BITNOTEQ[Shot 30,1] GOTO[Shot 8,10]` |
| 16 | Shot | 8 | 10 | ja | `GOTO[Collided 8,10] BITNOTEQ[Shot 30,1] GOTO[Shot 8,10]` |
| 1 | Collided | 20 | 2 | nej | `GOTO[Collided 20,2] BITNOTEQ[Shot 30,1] GOTO[Shot 20,2]` |
| 1 | Shot | 20 | 2 | ja | `GOTO[Collided 20,2] BITNOTEQ[Shot 30,1] GOTO[Shot 20,2]` |
| 21 | Collided | 3 | 1 | nej | `GOTO[Collided 3,1] BITNOTEQ[Shot 30,1] GOTO[Shot 3,1]` |
| 21 | Shot | 3 | 1 | ja | `GOTO[Collided 3,1] BITNOTEQ[Shot 30,1] GOTO[Shot 3,1]` |
| 22 | Collided | 5 | 1 | nej | `GOTO[Collided 5,1] BITNOTEQ[Shot 30,1] GOTO[Shot 5,1]` |
| 22 | Shot | 5 | 1 | ja | `GOTO[Collided 5,1] BITNOTEQ[Shot 30,1] GOTO[Shot 5,1]` |
| 33 | Collided | 83 | 1 | nej | `GOTO[Collided 83,1] BITNOTEQ[Shot 30,1] GOTO[Shot 83,1]` |
| 33 | Shot | 83 | 1 | ja | `GOTO[Collided 83,1] BITNOTEQ[Shot 30,1] GOTO[Shot 83,1]` |
| 41 | Collided | 68 | 6 | nej | `GOTO[Collided 68,6] BITNOTEQ[Shot 30,1] GOTO[Shot 68,6]` |
| 41 | Shot | 68 | 6 | ja | `GOTO[Collided 68,6] BITNOTEQ[Shot 30,1] GOTO[Shot 68,6]` |
| 43 | Collided | 13 | 12 | nej | `GOTO[Collided 13,12] BITNOTEQ[Shot 30,1] GOTO[Shot 13,12]` |
| 43 | Shot | 13 | 12 | ja | `GOTO[Collided 13,12] BITNOTEQ[Shot 30,1] GOTO[Shot 13,12]` |
| 46 | Collided | 7 | 1 | nej | `GOTO[Collided 7,1] BITNOTEQ[Shot 30,1] GOTO[Shot 7,1]` |
| 46 | Shot | 7 | 1 | ja | `GOTO[Collided 7,1] BITNOTEQ[Shot 30,1] GOTO[Shot 7,1]` |
| 52 | Collided | 16 | 6 | nej | `GOTO[Collided 16,6] BITNOTEQ[Shot 30,1] GOTO[Shot 16,6]` |
| 52 | Shot | 16 | 6 | ja | `GOTO[Collided 16,6] BITNOTEQ[Shot 30,1] GOTO[Shot 16,6]` |
| 57 | Collided | 83 | 28 | nej | `GOTO[Collided 83,28]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 1 | 28 | Shot | 23 | ja |
| 1 | 28 | Shot | 54 | ja |
| 1 | 28 | Shot | 55 | ja |
| 3 | 2 | Collided | 37 | nej |
| 3 | 2 | Shot | 37 | ja |
| 5 | 3 | Collided | 38 | nej |
| 5 | 3 | Shot | 38 | ja |
| 7 | 2 | Collided | 37 | nej |
| 7 | 3 | Collided | 48 | nej |
| 7 | 3 | Shot | 48 | ja |
| 8 | 17 | Shot | 17 | ja |
| 8 | 11 | Collided | 17 | nej |
| 13 | 11 | Collided | 45 | nej |
| 13 | 11 | Shot | 45 | ja |
| 16 | 5 | Collided | 53 | nej |
| 16 | 5 | Shot | 53 | ja |
| 20 | 3 | Collided | 7 | nej |
| 20 | 3 | Shot | 7 | ja |
| 68 | 5 | Collided | 42 | nej |
| 68 | 5 | Shot | 42 | ja |
| 83 | 2 | Collided | 47 | nej |
| 83 | 2 | Shot | 47 | ja |

## Areal 3 —  NORTH PASSAGE 

- Skala: 6 · Objekter: 35 (entrance ×2 · cube ×16 · sensor ×1 · wall ×1 · polygon ×6 · polygon ×3 · polygon ×4 · group ×2) · Med FCL: 11
- Nøgler: obj 31 → nøgle 8
- Sensorer (type 2): obj 9
- Grupper (type 15): obj 7 (3 børn), obj 8 (3 børn)
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 2 | 37 | nej | `GOTO[Collided 2,37] BITNOTEQ[Shot 30,1] GOTO[Shot 2,37]` |
| 2 | Shot | 2 | 37 | ja | `GOTO[Collided 2,37] BITNOTEQ[Shot 30,1] GOTO[Shot 2,37]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 2 | 21 | Collided | 1 | nej |
| 2 | 21 | Shot | 1 | ja |

## Areal 4 —   OVERPOWERED  

- Skala: 16 · Objekter: 22 (entrance ×2 · cube ×5 · wall ×7 · pyramid ×3 · polygon ×2 · polygon ×2 · polygon ×1) · Med FCL: 10
- Nøgler: obj 14 → nøgle 2, obj 14 → nøgle 1
- Lokale entrances: id 255, id 2

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 1 | Collided | 1 | 27 | nej | `GOTO[Collided 1,27] BITNOTEQ[Shot 30,1] GOTO[Shot 1,27]` |
| 1 | Shot | 1 | 27 | ja | `GOTO[Collided 1,27] BITNOTEQ[Shot 30,1] GOTO[Shot 1,27]` |
| 20 | Collided | 84 | 139 | nej | `GOTO[Collided 84,139]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 1 | 24 | Collided | 2 | nej |
| 1 | 24 | Shot | 2 | ja |

## Areal 5 —  YOU COLLAPSE  

- Skala: 6 · Objekter: 25 (entrance ×2 · cube ×10 · wall ×3 · pyramid ×2 · pyramid ×6 · pyramid ×2) · Med FCL: 7
- Nøgler: obj 18 → nøgle 7
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 1 | 26 | nej | `GOTO[Collided 1,26]` |
| 3 | Collided | 2 | 38 | nej | `GOTO[Collided 2,38] BITNOTEQ[Shot 30,1] GOTO[Shot 2,38]` |
| 3 | Shot | 2 | 38 | ja | `GOTO[Collided 2,38] BITNOTEQ[Shot 30,1] GOTO[Shot 2,38]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 2 | 22 | Collided | 1 | nej |
| 2 | 22 | Shot | 1 | ja |

## Areal 6 — PENTACLE FOUND 

- Skala: 6 · Objekter: 39 (entrance ×4 · cube ×19 · sensor ×1 · wall ×8 · pyramid ×2 · pyramid ×1 · pyramid ×1 · polygon ×1 · polygon ×2) · Med FCL: 6
- Sensorer (type 2): obj 125
- Lokale entrances: id 255, id 2, id 4, id 8

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 5 | Collided | 39 | 6 | nej | `GOTO[Collided 39,6] BITNOTEQ[Shot 30,1] PRINT[Shot 8,0]` |
| 7 | Collided | 39 | 8 | nej | `GOTO[Collided 39,8] BITNOTEQ[Shot 30,1] GOTO[Shot 39,8]` |
| 7 | Shot | 39 | 8 | ja | `GOTO[Collided 39,8] BITNOTEQ[Shot 30,1] GOTO[Shot 39,8]` |
| 1 | Collided | 15 | 5 | nej | `GOTO[Collided 15,5] BITNOTEQ[Shot 30,1] GOTO[Shot 15,5]` |
| 1 | Shot | 15 | 5 | ja | `GOTO[Collided 15,5] BITNOTEQ[Shot 30,1] GOTO[Shot 15,5]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 15 | 6 | Collided | 2 | nej |
| 15 | 6 | Shot | 2 | ja |
| 39 | 5 | Collided | 4 | nej |
| 39 | 5 | Shot | 4 | ja |
| 39 | 7 | Collided | 8 | nej |
| 39 | 7 | Shot | 8 | ja |

## Areal 7 — REVITALISATION 

- Skala: 6 · Objekter: 28 (entrance ×2 · cube ×11 · wall ×7 · pyramid ×2 · pyramid ×3 · pyramid ×1 · pyramid ×1 · polygon ×1) · Med FCL: 9
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 2 | 37 | nej | `GOTO[Collided 2,37]` |
| 3 | Collided | 2 | 48 | nej | `GOTO[Collided 2,48] BITNOTEQ[Shot 30,1] GOTO[Shot 2,48]` |
| 3 | Shot | 2 | 48 | ja | `GOTO[Collided 2,48] BITNOTEQ[Shot 30,1] GOTO[Shot 2,48]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 2 | 46 | Collided | 1 | nej |
| 2 | 46 | Shot | 1 | ja |

## Areal 8 —   FATAL FALL   

- Skala: 7 · Objekter: 28 (entrance ×8 · cube ×11 · wall ×4 · pyramid ×1 · polygon ×2 · polygon ×2) · Med FCL: 12
- Lokale entrances: id 1, id 255, id 16, id 4, id 6, id 2, id 9, id 10

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 17 | Shot | 2 | 17 | ja | `BITNOTEQ[Shot 30,1] GOTO[Shot 2,17]` |
| 19 | Collided | 27 | 1 | nej | `GOTO[Collided 27,1] BITNOTEQ[Shot 30,1] GOTO[Shot 27,1]` |
| 19 | Shot | 27 | 1 | ja | `GOTO[Collided 27,1] BITNOTEQ[Shot 30,1] GOTO[Shot 27,1]` |
| 5 | Collided | 12 | 4 | nej | `GOTO[Collided 12,4] BITNOTEQ[Shot 30,1] GOTO[Shot 12,4]` |
| 5 | Shot | 12 | 4 | ja | `GOTO[Collided 12,4] BITNOTEQ[Shot 30,1] GOTO[Shot 12,4]` |
| 3 | Collided | 9 | 4 | nej | `GOTO[Collided 9,4] BITNOTEQ[Shot 30,1] GOTO[Shot 9,4]` |
| 3 | Shot | 9 | 4 | ja | `GOTO[Collided 9,4] BITNOTEQ[Shot 30,1] GOTO[Shot 9,4]` |
| 7 | Collided | 103 | 1 | nej | `GOTO[Collided 103,1] BITNOTEQ[Shot 30,1] GOTO[Shot 103,1]` |
| 7 | Shot | 103 | 1 | ja | `GOTO[Collided 103,1] BITNOTEQ[Shot 30,1] GOTO[Shot 103,1]` |
| 11 | Collided | 2 | 17 | nej | `GOTO[Collided 2,17]` |
| 21 | Collided | 97 | 1 | nej | `GOTO[Collided 97,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 2 | 16 | Collided | 10 | nej |
| 2 | 16 | Shot | 10 | ja |
| 9 | 3 | Collided | 4 | nej |
| 9 | 3 | Shot | 4 | ja |
| 12 | 3 | Collided | 6 | nej |
| 12 | 3 | Shot | 6 | ja |
| 27 | 2 | Collided | 9 | nej |
| 27 | 2 | Shot | 9 | ja |
| 103 | 11 | Collided | 2 | nej |
| 103 | 11 | Shot | 2 | ja |

## Areal 9 —    NO EFFECT   

- Skala: 4 · Objekter: 6 (entrance ×3 · cube ×1 · polygon ×2) · Med FCL: 3
- Lokale entrances: id 1, id 255, id 4

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 10 | 1 | nej | `GOTO[Collided 10,1] BITNOTEQ[Shot 30,1] GOTO[Shot 10,1]` |
| 2 | Shot | 10 | 1 | ja | `GOTO[Collided 10,1] BITNOTEQ[Shot 30,1] GOTO[Shot 10,1]` |
| 3 | Collided | 8 | 4 | nej | `GOTO[Collided 8,4] BITNOTEQ[Shot 30,1] GOTO[Shot 8,4]` |
| 3 | Shot | 8 | 4 | ja | `GOTO[Collided 8,4] BITNOTEQ[Shot 30,1] GOTO[Shot 8,4]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 8 | 3 | Collided | 4 | nej |
| 8 | 3 | Shot | 4 | ja |
| 10 | 2 | Collided | 1 | nej |
| 10 | 2 | Shot | 1 | ja |

## Areal 10 —  YOU DID IT !  

- Skala: 7 · Objekter: 33 (entrance ×9 · cube ×8 · wall ×12 · pyramid ×1 · polygon ×2 · group ×1) · Med FCL: 19
- Grupper (type 15): obj 13 (1 børn)
- Lokale entrances: id 255, id 4, id 6, id 8, id 10, id 1, id 20, id 26, id 27

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 3 | Collided | 28 | 1 | nej | `SETVAR[Collided 1,1] GOTO[Collided 28,1] BITNOTEQ[Shot 30,1] GOTO[Shot 28,1]` |
| 3 | Shot | 28 | 1 | ja | `SETVAR[Collided 1,1] GOTO[Collided 28,1] BITNOTEQ[Shot 30,1] GOTO[Shot 28,1]` |
| 5 | Collided | 16 | 4 | nej | `GOTO[Collided 16,4] BITNOTEQ[Shot 30,1] GOTO[Shot 16,4]` |
| 5 | Shot | 16 | 4 | ja | `GOTO[Collided 16,4] BITNOTEQ[Shot 30,1] GOTO[Shot 16,4]` |
| 2 | Collided | 9 | 1 | nej | `GOTO[Collided 9,1] BITNOTEQ[Shot 30,1] GOTO[Shot 9,1]` |
| 2 | Shot | 9 | 1 | ja | `GOTO[Collided 9,1] BITNOTEQ[Shot 30,1] GOTO[Shot 9,1]` |
| 9 | Collided | 30 | 1 | nej | `GOTO[Collided 30,1] BITNOTEQ[Shot 30,1] GOTO[Shot 30,1]` |
| 9 | Shot | 30 | 1 | ja | `GOTO[Collided 30,1] BITNOTEQ[Shot 30,1] GOTO[Shot 30,1]` |
| 19 | Collided | 31 | 1 | nej | `GOTO[Collided 31,1] BITNOTEQ[Shot 30,1] GOTO[Shot 31,1]` |
| 19 | Shot | 31 | 1 | ja | `GOTO[Collided 31,1] BITNOTEQ[Shot 30,1] GOTO[Shot 31,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 9 | 2 | Collided | 1 | nej |
| 9 | 2 | Shot | 1 | ja |
| 16 | 3 | Collided | 6 | nej |
| 16 | 3 | Shot | 6 | ja |
| 28 | 2 | Collided | 4 | nej |
| 28 | 2 | Shot | 4 | ja |
| 30 | 2 | Collided | 10 | nej |
| 30 | 2 | Shot | 10 | ja |
| 31 | 2 | Collided | 20 | nej |
| 31 | 2 | Shot | 20 | ja |
| 37 | 20 | Collided | 27 | nej |
| 53 | 9 | Collided | 27 | nej |
| 68 | 11 | Collided | 27 | nej |

## Areal 11 —     CRUSHED    

- Skala: 8 · Objekter: 25 (entrance ×5 · cube ×7 · wall ×13) · Med FCL: 14
- Lokale entrances: id 255, id 21, id 23, id 24, id 3

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 16 | Shot | 33 | 1 | ja | `BITNOTEQ[Shot 30,1] GOTO[Shot 33,1]` |
| 17 | Collided | 13 | 6 | nej | `GOTO[Collided 13,6] BITNOTEQ[Shot 30,1] GOTO[Shot 13,6]` |
| 17 | Shot | 13 | 6 | ja | `GOTO[Collided 13,6] BITNOTEQ[Shot 30,1] GOTO[Shot 13,6]` |
| 1 | Collided | 23 | 6 | nej | `GOTO[Collided 23,6] SYNCSND[Collided 8,0] SCREEN[Collided 0,0]` |
| 11 | Collided | 97 | 1 | nej | `GOTO[Collided 97,1] BITNOTEQ[Shot 30,1] GOTO[Shot 97,1]` |
| 11 | Shot | 97 | 1 | ja | `GOTO[Collided 97,1] BITNOTEQ[Shot 30,1] GOTO[Shot 97,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 13 | 5 | Collided | 21 | nej |
| 13 | 5 | Shot | 21 | ja |
| 23 | 4 | Collided | 24 | nej |
| 255 | 166 | Collided | 3 | nej |

## Areal 12 —    NO ENTRY    

- Skala: 4 · Objekter: 7 (entrance ×4 · wall ×1 · polygon ×2) · Med FCL: 3
- Lokale entrances: id 1, id 255, id 4, id 6

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 3 | Collided | 8 | 6 | nej | `GOTO[Collided 8,6] BITNOTEQ[Shot 30,1] GOTO[Shot 8,6]` |
| 3 | Shot | 8 | 6 | ja | `GOTO[Collided 8,6] BITNOTEQ[Shot 30,1] GOTO[Shot 8,6]` |
| 2 | Collided | 13 | 1 | nej | `GOTO[Collided 13,1] BITNOTEQ[Shot 30,1] GOTO[Shot 13,1]` |
| 2 | Shot | 13 | 1 | ja | `GOTO[Collided 13,1] BITNOTEQ[Shot 30,1] GOTO[Shot 13,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 8 | 5 | Collided | 4 | nej |
| 8 | 5 | Shot | 4 | ja |
| 13 | 2 | Collided | 1 | nej |
| 13 | 2 | Shot | 1 | ja |
| 34 | 6 | Collided | 6 | nej |

## Areal 13 —  CASTLE MASTER 

- Skala: 7 · Objekter: 37 (entrance ×7 · cube ×11 · wall ×14 · pyramid ×1 · polygon ×2 · group ×2) · Med FCL: 23
- Grupper (type 15): obj 19 (1 børn), obj 27 (1 børn)
- Lokale entrances: id 255, id 1, id 4, id 6, id 7, id 8, id 12

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 3 | Collided | 26 | 5 | nej | `GOTO[Collided 26,5] BITNOTEQ[Shot 30,1] GOTO[Shot 26,5]` |
| 3 | Shot | 26 | 5 | ja | `GOTO[Collided 26,5] BITNOTEQ[Shot 30,1] GOTO[Shot 26,5]` |
| 2 | Collided | 12 | 1 | nej | `GOTO[Collided 12,1] BITNOTEQ[Shot 30,1] GOTO[Shot 12,1]` |
| 2 | Shot | 12 | 1 | ja | `GOTO[Collided 12,1] BITNOTEQ[Shot 30,1] GOTO[Shot 12,1]` |
| 5 | Collided | 11 | 21 | nej | `GOTO[Collided 11,21] BITNOTEQ[Shot 30,1] GOTO[Shot 11,21]` |
| 5 | Shot | 11 | 21 | ja | `GOTO[Collided 11,21] BITNOTEQ[Shot 30,1] GOTO[Shot 11,21]` |
| 9 | Collided | 17 | 1 | nej | `GOTO[Collided 17,1] BITNOTEQ[Shot 30,1] GOTO[Shot 17,1]` |
| 9 | Shot | 17 | 1 | ja | `GOTO[Collided 17,1] BITNOTEQ[Shot 30,1] GOTO[Shot 17,1]` |
| 10 | Collided | 22 | 1 | nej | `GOTO[Collided 22,1] BITNOTEQ[Shot 30,1] GOTO[Shot 22,1]` |
| 10 | Shot | 22 | 1 | ja | `GOTO[Collided 22,1] BITNOTEQ[Shot 30,1] GOTO[Shot 22,1]` |
| 11 | Collided | 2 | 45 | nej | `GOTO[Collided 2,45] BITNOTEQ[Shot 30,1] GOTO[Shot 2,45]` |
| 11 | Shot | 2 | 45 | ja | `GOTO[Collided 2,45] BITNOTEQ[Shot 30,1] GOTO[Shot 2,45]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 2 | 43 | Collided | 12 | nej |
| 2 | 43 | Shot | 12 | ja |
| 11 | 17 | Collided | 6 | nej |
| 11 | 17 | Shot | 6 | ja |
| 12 | 2 | Collided | 1 | nej |
| 12 | 2 | Shot | 1 | ja |
| 17 | 2 | Collided | 7 | nej |
| 17 | 2 | Shot | 7 | ja |
| 22 | 2 | Collided | 8 | nej |
| 22 | 2 | Shot | 8 | ja |
| 26 | 4 | Collided | 4 | nej |
| 26 | 4 | Shot | 4 | ja |

## Areal 14 —  RUN SELECTED  

- Skala: 6 · Objekter: 34 (entrance ×3 · cube ×25 · sensor ×1 · wall ×5) · Med FCL: 2
- Sensorer (type 2): obj 125
- Lokale entrances: id 1, id 255, id 32

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 35 | 6 | nej | `GOTO[Collided 35,6] BITNOTEQ[Shot 30,1] GOTO[Shot 35,6]` |
| 2 | Shot | 35 | 6 | ja | `GOTO[Collided 35,6] BITNOTEQ[Shot 30,1] GOTO[Shot 35,6]` |
| 31 | Collided | 81 | 227 | nej | `GOTO[Collided 81,227] BITNOTEQ[Shot 30,1] GOTO[Shot 81,227]` |
| 31 | Shot | 81 | 227 | ja | `GOTO[Collided 81,227] BITNOTEQ[Shot 30,1] GOTO[Shot 81,227]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 35 | 5 | Collided | 1 | nej |
| 35 | 5 | Shot | 1 | ja |
| 81 | 4 | Collided | 32 | nej |
| 81 | 4 | Shot | 32 | ja |

## Areal 15 —  OUT OF REACH  

- Skala: 7 · Objekter: 25 (entrance ×4 · cube ×7 · wall ×4 · pyramid ×4 · polygon ×3 · polygon ×3) · Med FCL: 16
- Lokale entrances: id 255, id 1, id 4, id 5

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 3 | Collided | 16 | 1 | nej | `GOTO[Collided 16,1] BITNOTEQ[Shot 30,1] GOTO[Shot 16,1]` |
| 3 | Shot | 16 | 1 | ja | `GOTO[Collided 16,1] BITNOTEQ[Shot 30,1] GOTO[Shot 16,1]` |
| 2 | Collided | 25 | 5 | nej | `GOTO[Collided 25,5] BITNOTEQ[Shot 30,1] GOTO[Shot 25,5]` |
| 2 | Shot | 25 | 5 | ja | `GOTO[Collided 25,5] BITNOTEQ[Shot 30,1] GOTO[Shot 25,5]` |
| 6 | Collided | 6 | 2 | nej | `GOTO[Collided 6,2] BITNOTEQ[Shot 30,1] GOTO[Shot 6,2]` |
| 6 | Shot | 6 | 2 | ja | `GOTO[Collided 6,2] BITNOTEQ[Shot 30,1] GOTO[Shot 6,2]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 6 | 1 | Collided | 5 | nej |
| 6 | 1 | Shot | 5 | ja |
| 16 | 2 | Collided | 4 | nej |
| 16 | 2 | Shot | 4 | ja |
| 25 | 4 | Collided | 1 | nej |
| 25 | 4 | Shot | 1 | ja |

## Areal 16 —   WAY BLOCKED  

- Skala: 4 · Objekter: 9 (entrance ×4 · wall ×1 · pyramid ×1 · pyramid ×1 · polygon ×2) · Med FCL: 5
- Lokale entrances: id 255, id 1, id 4, id 6

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 3 | Collided | 10 | 6 | nej | `GOTO[Collided 10,6] BITNOTEQ[Shot 30,1] GOTO[Shot 10,6]` |
| 3 | Shot | 10 | 6 | ja | `GOTO[Collided 10,6] BITNOTEQ[Shot 30,1] GOTO[Shot 10,6]` |
| 2 | Collided | 15 | 4 | nej | `GOTO[Collided 15,4] BITNOTEQ[Shot 30,1] GOTO[Shot 15,4]` |
| 2 | Shot | 15 | 4 | ja | `GOTO[Collided 15,4] BITNOTEQ[Shot 30,1] GOTO[Shot 15,4]` |
| 5 | Collided | 2 | 53 | nej | `GOTO[Collided 2,53] BITNOTEQ[Shot 30,1] GOTO[Shot 2,53]` |
| 5 | Shot | 2 | 53 | ja | `GOTO[Collided 2,53] BITNOTEQ[Shot 30,1] GOTO[Shot 2,53]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 2 | 52 | Collided | 6 | nej |
| 2 | 52 | Shot | 6 | ja |
| 10 | 5 | Collided | 4 | nej |
| 10 | 5 | Shot | 4 | ja |
| 15 | 3 | Collided | 1 | nej |
| 15 | 3 | Shot | 1 | ja |

## Areal 17 —    OOOOFFF!    

- Skala: 14 · Objekter: 31 (entrance ×3 · cube ×9 · wall ×6 · pyramid ×4 · pyramid ×2 · polygon ×5 · polygon ×1 · polygon ×1) · Med FCL: 11
- Nøgler: obj 29 → nøgle 9
- Lokale entrances: id 255, id 1, id 25

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 13 | 7 | nej | `GOTO[Collided 13,7] BITNOTEQ[Shot 30,1] GOTO[Shot 13,7]` |
| 2 | Shot | 13 | 7 | ja | `GOTO[Collided 13,7] BITNOTEQ[Shot 30,1] GOTO[Shot 13,7]` |
| 6 | Collided | 32 | 1 | nej | `GOTO[Collided 32,1] BITNOTEQ[Shot 30,1] GOTO[Shot 32,1]` |
| 6 | Shot | 32 | 1 | ja | `GOTO[Collided 32,1] BITNOTEQ[Shot 30,1] GOTO[Shot 32,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 13 | 9 | Collided | 1 | nej |
| 13 | 9 | Shot | 1 | ja |
| 32 | 2 | Collided | 25 | nej |
| 32 | 2 | Shot | 25 | ja |

## Areal 18 — GLUG GLUG GLUG 

- Skala: 16 · Objekter: 28 (entrance ×3 · cube ×9 · sensor ×1 · wall ×7 · pyramid ×2 · pyramid ×2 · pyramid ×2 · polygon ×2) · Med FCL: 7
- Sensorer (type 2): obj 126
- Lokale entrances: id 255, id 1, id 4

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 65 | 8 | nej | `GOTO[Collided 65,8] BITNOTEQ[Shot 30,1] GOTO[Shot 65,8]` |
| 2 | Shot | 65 | 8 | ja | `GOTO[Collided 65,8] BITNOTEQ[Shot 30,1] GOTO[Shot 65,8]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 65 | 7 | Collided | 1 | nej |
| 65 | 7 | Shot | 1 | ja |

## Areal 19 —    TOO WEAK    

- Skala: 16 · Objekter: 49 (entrance ×4 · cube ×9 · sensor ×1 · wall ×6 · pyramid ×1 · pyramid ×1 · pyramid ×18 · pyramid ×2 · polygon ×2 · polygon ×3 · group ×2) · Med FCL: 29
- Sensorer (type 2): obj 11
- Grupper (type 15): obj 6 (3 børn), obj 10 (3 børn)
- Lokale entrances: id 255, id 1, id 13, id 50

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 78 | 2 | nej | `GOTO[Collided 78,2] BITNOTEQ[Shot 30,1] GOTO[Shot 78,2]` |
| 2 | Shot | 78 | 2 | ja | `GOTO[Collided 78,2] BITNOTEQ[Shot 30,1] GOTO[Shot 78,2]` |
| 12 | Collided | 76 | 3 | nej | `GOTO[Collided 76,3] BITNOTEQ[Shot 30,1] GOTO[Shot 76,3]` |
| 12 | Shot | 76 | 3 | ja | `GOTO[Collided 76,3] BITNOTEQ[Shot 30,1] GOTO[Shot 76,3]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 60 | 3 | Shot | 50 | ja |
| 76 | 7 | Collided | 13 | nej |
| 76 | 7 | Shot | 13 | ja |
| 78 | 4 | Collided | 1 | nej |
| 78 | 4 | Shot | 1 | ja |

## Areal 20 —   WILDERNESS   

- Skala: 4 · Objekter: 34 (entrance ×11 · cube ×8 · wall ×5 · pyramid ×1 · pyramid ×1 · polygon ×4 · polygon ×3 · group ×1) · Med FCL: 8
- Grupper (type 15): obj 11 (1 børn)
- Lokale entrances: id 255, id 4, id 1, id 6, id 8, id 2, id 14, id 18, id 16, id 23, id 24

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 3 | Collided | 2 | 7 | nej | `GOTO[Collided 2,7] BITNOTEQ[Shot 30,1] GOTO[Shot 2,7]` |
| 3 | Shot | 2 | 7 | ja | `GOTO[Collided 2,7] BITNOTEQ[Shot 30,1] GOTO[Shot 2,7]` |
| 9 | Collided | 1 | 18 | nej | `GOTO[Collided 1,18] INVISQ[Shot 29,0] BITNOTEQ[Shot 30,1] GOTO[Shot 1,18]` |
| 9 | Shot | 1 | 18 | ja | `GOTO[Collided 1,18] INVISQ[Shot 29,0] BITNOTEQ[Shot 30,1] GOTO[Shot 1,18]` |
| 15 | Collided | 25 | 1 | nej | `GOTO[Collided 25,1] BITNOTEQ[Shot 30,1] GOTO[Shot 25,1]` |
| 15 | Shot | 25 | 1 | ja | `GOTO[Collided 25,1] BITNOTEQ[Shot 30,1] GOTO[Shot 25,1]` |
| 17 | Collided | 26 | 1 | nej | `GOTO[Collided 26,1] BITNOTEQ[Shot 30,1] GOTO[Shot 26,1]` |
| 17 | Shot | 26 | 1 | ja | `GOTO[Collided 26,1] BITNOTEQ[Shot 30,1] GOTO[Shot 26,1]` |
| 20 | Collided | 41 | 5 | nej | `GOTO[Collided 41,5] BITNOTEQ[Shot 30,1] GOTO[Shot 41,5]` |
| 20 | Shot | 41 | 5 | ja | `GOTO[Collided 41,5] BITNOTEQ[Shot 30,1] GOTO[Shot 41,5]` |
| 19 | Collided | 40 | 5 | nej | `GOTO[Collided 40,5] BITNOTEQ[Shot 30,1] PRINT[Shot 8,0]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 1 | 2 | Collided | 14 | nej |
| 1 | 2 | Shot | 14 | ja |
| 2 | 1 | Collided | 2 | nej |
| 2 | 1 | Shot | 2 | ja |
| 25 | 3 | Collided | 16 | nej |
| 25 | 3 | Shot | 16 | nej |
| 26 | 3 | Collided | 18 | nej |
| 26 | 3 | Shot | 18 | ja |
| 40 | 4 | Collided | 24 | nej |
| 40 | 4 | Shot | 24 | ja |
| 41 | 4 | Collided | 23 | nej |
| 41 | 4 | Shot | 23 | ja |

## Areal 21 — CRAWL SELECTED 

- Skala: 16 · Objekter: 36 (entrance ×5 · cube ×3 · sensor ×1 · wall ×2 · pyramid ×1 · pyramid ×4 · pyramid ×4 · pyramid ×6 · polygon ×7 · polygon ×1 · polygon ×1 · group ×1) · Med FCL: 8
- Sensorer (type 2): obj 32
- Grupper (type 15): obj 28 (3 børn)
- Lokale entrances: id 255, id 1, id 4, id 26, id 27

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 49 | 10 | nej | `GOTO[Collided 49,10] BITNOTEQ[Shot 30,1] GOTO[Shot 49,10]` |
| 2 | Shot | 49 | 10 | ja | `GOTO[Collided 49,10] BITNOTEQ[Shot 30,1] GOTO[Shot 49,10]` |
| 3 | Collided | 58 | 1 | nej | `GOTO[Collided 58,1] BITNOTEQ[Shot 30,1] GOTO[Shot 58,1]` |
| 3 | Shot | 58 | 1 | ja | `GOTO[Collided 58,1] BITNOTEQ[Shot 30,1] GOTO[Shot 58,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 49 | 8 | Collided | 26 | nej |
| 58 | 2 | Collided | 27 | nej |
| 58 | 2 | Shot | 27 | ja |

## Areal 22 —  WALK SELECTED 

- Skala: 16 · Objekter: 48 (entrance ×3 · cube ×9 · sensor ×1 · wall ×4 · pyramid ×3 · pyramid ×2 · pyramid ×6 · pyramid ×1 · pyramid ×2 · pyramid ×2 · polygon ×3 · polygon ×6 · polygon ×4 · group ×2) · Med FCL: 10
- Nøgler: obj 37 → nøgle 5
- Sensorer (type 2): obj 43
- Grupper (type 15): obj 41 (2 børn), obj 42 (2 børn)
- Lokale entrances: id 255, id 4, id 1

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 13 | 8 | nej | `GOTO[Collided 13,8] BITNOTEQ[Shot 30,1] GOTO[Shot 13,8]` |
| 2 | Shot | 13 | 8 | ja | `GOTO[Collided 13,8] BITNOTEQ[Shot 30,1] GOTO[Shot 13,8]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 13 | 10 | Collided | 1 | nej |
| 13 | 10 | Shot | 1 | ja |

## Areal 23 —     CRUSHED    

- Skala: 8 · Objekter: 29 (entrance ×4 · cube ×9 · wall ×16) · Med FCL: 15
- Lokale entrances: id 1, id 255, id 5, id 6

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 1 | 26 | nej | `GOTO[Collided 1,26]` |
| 3 | Collided | 24 | 5 | nej | `GOTO[Collided 24,5] SYNCSND[Collided 8,0] SCREEN[Collided 0,0]` |
| 4 | Collided | 11 | 24 | nej | `GOTO[Collided 11,24] SYNCSND[Collided 8,0] SCREEN[Collided 0,0]` |
| 7 | Collided | 33 | 1 | nej | `GOTO[Collided 33,1] BITNOTEQ[Shot 30,1] GOTO[Shot 33,1]` |
| 7 | Shot | 33 | 1 | ja | `GOTO[Collided 33,1] BITNOTEQ[Shot 30,1] GOTO[Shot 33,1]` |
| 8 | Shot | 49 | 1 | ja | `BITNOTEQ[Shot 30,1] GOTO[Shot 49,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 11 | 1 | Collided | 6 | nej |
| 24 | 3 | Collided | 5 | nej |
| 33 | 2 | Collided | 1 | nej |
| 33 | 2 | Shot | 1 | ja |

## Areal 24 —     CRUSHED    

- Skala: 8 · Objekter: 26 (entrance ×5 · cube ×6 · wall ×13 · polygon ×2) · Med FCL: 18
- Lokale entrances: id 1, id 255, id 4, id 5, id 7

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 3 | Collided | 23 | 5 | nej | `GOTO[Collided 23,5] SYNCSND[Collided 8,0] SCREEN[Collided 0,0]` |
| 2 | Collided | 49 | 1 | nej | `GOTO[Collided 49,1] BITNOTEQ[Shot 30,1] GOTO[Shot 49,1]` |
| 2 | Shot | 49 | 1 | ja | `GOTO[Collided 49,1] BITNOTEQ[Shot 30,1] GOTO[Shot 49,1]` |
| 6 | Collided | 65 | 1 | nej | `GOTO[Collided 65,1] BITNOTEQ[Shot 30,1] GOTO[Shot 65,1]` |
| 6 | Shot | 65 | 1 | ja | `GOTO[Collided 65,1] BITNOTEQ[Shot 30,1] GOTO[Shot 65,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 23 | 3 | Collided | 5 | nej |
| 49 | 2 | Collided | 1 | nej |
| 49 | 2 | Shot | 1 | ja |
| 65 | 2 | Collided | 7 | nej |
| 65 | 2 | Shot | 7 | ja |

## Areal 25 —  AAAAAARRRGH!  

- Skala: 4 · Objekter: 6 (entrance ×3 · cube ×1 · wall ×1 · polygon ×1) · Med FCL: 2
- Lokale entrances: id 1, id 255, id 5

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 3 | Collided | 20 | 16 | nej | `GOTO[Collided 20,16] INVIS[Shot 30,1] GOTO[Shot 20,16]` |
| 3 | Shot | 20 | 16 | nej | `GOTO[Collided 20,16] INVIS[Shot 30,1] GOTO[Shot 20,16]` |
| 4 | Collided | 15 | 1 | nej | `GOTO[Collided 15,1] BITNOTEQ[Shot 30,1] GOTO[Shot 15,1]` |
| 4 | Shot | 15 | 1 | ja | `GOTO[Collided 15,1] BITNOTEQ[Shot 30,1] GOTO[Shot 15,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 15 | 2 | Collided | 5 | nej |
| 15 | 2 | Shot | 5 | ja |
| 20 | 15 | Collided | 1 | nej |
| 20 | 15 | Shot | 1 | ja |

## Areal 26 —  KEY COLLECTED 

- Skala: 4 · Objekter: 9 (entrance ×3 · cube ×1 · wall ×2 · polygon ×2 · polygon ×1) · Med FCL: 3
- Lokale entrances: id 1, id 255, id 5

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 3 | Collided | 20 | 18 | nej | `GOTO[Collided 20,18] BITNOTEQ[Shot 30,1] GOTO[Shot 20,18]` |
| 3 | Shot | 20 | 18 | ja | `GOTO[Collided 20,18] BITNOTEQ[Shot 30,1] GOTO[Shot 20,18]` |
| 4 | Collided | 13 | 4 | nej | `GOTO[Collided 13,4] BITNOTEQ[Shot 30,1] GOTO[Shot 13,4]` |
| 4 | Shot | 13 | 4 | ja | `GOTO[Collided 13,4] BITNOTEQ[Shot 30,1] GOTO[Shot 13,4]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 13 | 3 | Collided | 5 | nej |
| 13 | 3 | Shot | 5 | ja |
| 20 | 17 | Collided | 1 | nej |
| 20 | 17 | Shot | 1 | ja |

## Areal 27 —  NO KEYS FOUND 

- Skala: 6 · Objekter: 30 (entrance ×4 · cube ×17 · sensor ×1 · wall ×6 · group ×2) · Med FCL: 7
- Sensorer (type 2): obj 127
- Grupper (type 15): obj 21 (1 børn), obj 22 (1 børn)
- Lokale entrances: id 255, id 3, id 1, id 28

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 8 | 9 | nej | `GOTO[Collided 8,9] BITNOTEQ[Shot 30,1] GOTO[Shot 8,9]` |
| 2 | Shot | 8 | 9 | ja | `GOTO[Collided 8,9] BITNOTEQ[Shot 30,1] GOTO[Shot 8,9]` |
| 4 | Collided | 80 | 227 | nej | `GOTO[Collided 80,227] BITNOTEQ[Shot 30,1] GOTO[Shot 80,227]` |
| 4 | Shot | 80 | 227 | ja | `GOTO[Collided 80,227] BITNOTEQ[Shot 30,1] GOTO[Shot 80,227]` |
| 17 | Collided | 27 | 28 | nej | `SOUND[Collided 19,0] GOTO[Collided 27,28] REDRAW[Collided 0,0] PRINT[Collided 25,0] DELAY[Collided 25,0] PRINT[Collided 16,0] DELAY[Collided 100,0] ADDVAR[Collided 29,-128]` |
| 23 | Collided | 94 | 139 | nej | `GOTO[Collided 94,139]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 8 | 19 | Collided | 1 | nej |
| 8 | 19 | Shot | 1 | ja |
| 27 | 17 | Collided | 28 | nej |
| 80 | 3 | Collided | 3 | nej |
| 80 | 3 | Shot | 3 | ja |

## Areal 28 — NEED RIGHT KEY 

- Skala: 16 · Objekter: 43 (entrance ×3 · cube ×11 · sensor ×1 · wall ×7 · polygon ×1 · polygon ×20) · Med FCL: 30
- Nøgler: obj 11 → nøgle 10, obj 11 → nøgle 4
- Sensorer (type 2): obj 125
- Lokale entrances: id 1, id 255, id 4

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 10 | 4 | nej | `GOTO[Collided 10,4] BITNOTEQ[Shot 30,1] GOTO[Shot 10,4]` |
| 2 | Shot | 10 | 4 | ja | `GOTO[Collided 10,4] BITNOTEQ[Shot 30,1] GOTO[Shot 10,4]` |
| 3 | Collided | 29 | 1 | nej | `GOTO[Collided 29,1] BITNOTEQ[Shot 30,1] GOTO[Shot 29,1]` |
| 3 | Shot | 29 | 1 | ja | `GOTO[Collided 29,1] BITNOTEQ[Shot 30,1] GOTO[Shot 29,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 10 | 3 | Collided | 1 | nej |
| 10 | 3 | Shot | 1 | ja |
| 29 | 19 | Collided | 4 | nej |
| 29 | 19 | Shot | 4 | ja |

## Areal 29 —  HIGH SPIRITS  

- Skala: 16 · Objekter: 29 (entrance ×4 · cube ×5 · wall ×5 · pyramid ×10 · polygon ×4 · polygon ×1) · Med FCL: 16
- Nøgler: obj 2 → nøgle 3
- Lokale entrances: id 255, id 14, id 1, id 22

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 19 | Collided | 28 | 4 | nej | `GOTO[Collided 28,4] BITNOTEQ[Shot 30,1] GOTO[Shot 28,4]` |
| 19 | Shot | 28 | 4 | ja | `GOTO[Collided 28,4] BITNOTEQ[Shot 30,1] GOTO[Shot 28,4]` |
| 20 | Collided | 30 | 16 | nej | `GOTO[Collided 30,16] SCREEN[Collided 1,0] REDRAW[Collided 0,0] DELAY[Collided 31,0] GOTO[Collided 29,22] SCREEN[Collided 1,0]` |
| 20 | Collided | 29 | 22 | nej | `GOTO[Collided 30,16] SCREEN[Collided 1,0] REDRAW[Collided 0,0] DELAY[Collided 31,0] GOTO[Collided 29,22] SCREEN[Collided 1,0]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 28 | 3 | Collided | 1 | nej |
| 28 | 3 | Shot | 1 | ja |
| 29 | 20 | Collided | 22 | nej |
| 30 | 6 | Collided | 14 | nej |

## Areal 30 —   RIGHT LEDGE  

- Skala: 16 · Objekter: 16 (entrance ×4 · cube ×6 · wall ×2 · polygon ×4) · Med FCL: 6
- Lokale entrances: id 1, id 255, id 4, id 16

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 10 | 10 | nej | `GOTO[Collided 10,10] BITNOTEQ[Shot 30,1] GOTO[Shot 10,10]` |
| 2 | Shot | 10 | 10 | ja | `GOTO[Collided 10,10] BITNOTEQ[Shot 30,1] GOTO[Shot 10,10]` |
| 6 | Collided | 29 | 14 | nej | `GOTO[Collided 29,14] SCREEN[Collided 1,0] REDRAW[Collided 0,0] DELAY[Collided 31,0] GOTO[Collided 30,4] SCREEN[Collided 1,0]` |
| 6 | Collided | 30 | 4 | nej | `GOTO[Collided 29,14] SCREEN[Collided 1,0] REDRAW[Collided 0,0] DELAY[Collided 31,0] GOTO[Collided 30,4] SCREEN[Collided 1,0]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 10 | 9 | Collided | 1 | nej |
| 10 | 9 | Shot | 1 | ja |
| 29 | 20 | Collided | 16 | nej |
| 30 | 6 | Collided | 4 | nej |

## Areal 31 —  WIZARD'S HUT  

- Skala: 9 · Objekter: 11 (entrance ×2 · cube ×5 · wall ×3 · polygon ×1) · Med FCL: 6
- Lokale entrances: id 255, id 1

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 10 | 20 | nej | `GOTO[Collided 10,20] BITNOTEQ[Shot 30,1] GOTO[Shot 10,20]` |
| 2 | Shot | 10 | 20 | ja | `GOTO[Collided 10,20] BITNOTEQ[Shot 30,1] GOTO[Shot 10,20]` |
| 3 | Collided | 104 | 1 | nej | `GOTO[Collided 104,1] BITNOTEQ[Shot 30,1] GOTO[Shot 104,1]` |
| 3 | Shot | 104 | 1 | ja | `GOTO[Collided 104,1] BITNOTEQ[Shot 30,1] GOTO[Shot 104,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 10 | 19 | Collided | 1 | nej |
| 10 | 19 | Shot | 1 | ja |
| 104 | 2 | Collided | 229 | nej |
| 104 | 2 | Shot | 229 | ja |

## Areal 32 — A POTION FOR...

- Skala: 16 · Objekter: 23 (entrance ×2 · cube ×13 · pyramid ×3 · pyramid ×3 · polygon ×2) · Med FCL: 11
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 17 | 25 | nej | `GOTO[Collided 17,25] BITNOTEQ[Shot 30,1] GOTO[Shot 17,25]` |
| 2 | Shot | 17 | 25 | ja | `GOTO[Collided 17,25] BITNOTEQ[Shot 30,1] GOTO[Shot 17,25]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 17 | 6 | Collided | 1 | nej |
| 17 | 6 | Shot | 1 | ja |

## Areal 33 —  CASTLE MASTER 

- Skala: 7 · Objekter: 23 (entrance ×6 · cube ×7 · wall ×9 · pyramid ×1) · Med FCL: 15
- Lokale entrances: id 1, id 255, id 4, id 5, id 8, id 10

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 23 | 1 | nej | `GOTO[Collided 23,1] BITNOTEQ[Shot 30,1] GOTO[Shot 23,1]` |
| 2 | Shot | 23 | 1 | ja | `GOTO[Collided 23,1] BITNOTEQ[Shot 30,1] GOTO[Shot 23,1]` |
| 3 | Collided | 34 | 4 | nej | `GOTO[Collided 34,4] BITNOTEQ[Shot 30,1] GOTO[Shot 34,4]` |
| 3 | Shot | 34 | 4 | ja | `GOTO[Collided 34,4] BITNOTEQ[Shot 30,1] GOTO[Shot 34,4]` |
| 6 | Collided | 41 | 1 | nej | `GOTO[Collided 41,1] BITNOTEQ[Shot 30,1] GOTO[Shot 41,1]` |
| 6 | Shot | 41 | 1 | ja | `GOTO[Collided 41,1] BITNOTEQ[Shot 30,1] GOTO[Shot 41,1]` |
| 7 | Collided | 46 | 1 | nej | `GOTO[Collided 46,1] BITNOTEQ[Shot 30,1] GOTO[Shot 46,1]` |
| 7 | Shot | 46 | 1 | ja | `GOTO[Collided 46,1] BITNOTEQ[Shot 30,1] GOTO[Shot 46,1]` |
| 9 | Collided | 47 | 1 | nej | `GOTO[Collided 47,1] BITNOTEQ[Shot 30,1] GOTO[Shot 47,1]` |
| 9 | Shot | 47 | 1 | ja | `GOTO[Collided 47,1] BITNOTEQ[Shot 30,1] GOTO[Shot 47,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 11 | 16 | Shot | 1 | ja |
| 23 | 7 | Collided | 1 | nej |
| 23 | 7 | Shot | 1 | ja |
| 34 | 3 | Collided | 4 | nej |
| 34 | 3 | Shot | 4 | ja |
| 41 | 3 | Collided | 5 | nej |
| 41 | 3 | Shot | 5 | ja |
| 46 | 2 | Collided | 8 | nej |
| 46 | 2 | Shot | 8 | ja |
| 47 | 2 | Collided | 10 | nej |
| 47 | 2 | Shot | 10 | ja |

## Areal 34 —    NO ENTRY    

- Skala: 4 · Objekter: 7 (entrance ×3 · cube ×1 · wall ×3) · Med FCL: 4
- Lokale entrances: id 1, id 255, id 4

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 35 | 1 | nej | `GOTO[Collided 35,1] BITNOTEQ[Shot 30,1] GOTO[Shot 35,1]` |
| 2 | Shot | 35 | 1 | ja | `GOTO[Collided 35,1] BITNOTEQ[Shot 30,1] GOTO[Shot 35,1]` |
| 3 | Collided | 33 | 4 | nej | `GOTO[Collided 33,4] BITNOTEQ[Shot 30,1] GOTO[Shot 33,4]` |
| 3 | Shot | 33 | 4 | ja | `GOTO[Collided 33,4] BITNOTEQ[Shot 30,1] GOTO[Shot 33,4]` |
| 6 | Collided | 12 | 6 | nej | `GOTO[Collided 12,6] REDRAW[Collided 0,0] DELAY[Collided 5,0]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 33 | 3 | Collided | 4 | nej |
| 33 | 3 | Shot | 4 | ja |
| 35 | 2 | Collided | 1 | nej |
| 35 | 2 | Shot | 1 | ja |

## Areal 35 —   FATAL FALL   

- Skala: 7 · Objekter: 12 (entrance ×4 · cube ×3 · wall ×4 · group ×1) · Med FCL: 5
- Grupper (type 15): obj 10 (1 børn)
- Lokale entrances: id 1, id 255, id 4, id 6

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 34 | 1 | nej | `GOTO[Collided 34,1] BITNOTEQ[Shot 30,1] GOTO[Shot 34,1]` |
| 2 | Shot | 34 | 1 | ja | `GOTO[Collided 34,1] BITNOTEQ[Shot 30,1] GOTO[Shot 34,1]` |
| 3 | Collided | 36 | 1 | nej | `GOTO[Collided 36,1] BITNOTEQ[Shot 30,1] GOTO[Shot 36,1]` |
| 3 | Shot | 36 | 1 | ja | `GOTO[Collided 36,1] BITNOTEQ[Shot 30,1] GOTO[Shot 36,1]` |
| 5 | Collided | 14 | 1 | nej | `GOTO[Collided 14,1] BITNOTEQ[Shot 30,1] GOTO[Shot 14,1]` |
| 5 | Shot | 14 | 1 | ja | `GOTO[Collided 14,1] BITNOTEQ[Shot 30,1] GOTO[Shot 14,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 14 | 2 | Collided | 6 | nej |
| 14 | 2 | Shot | 6 | ja |
| 34 | 2 | Collided | 1 | nej |
| 34 | 2 | Shot | 1 | ja |
| 36 | 2 | Collided | 4 | nej |
| 36 | 2 | Shot | 4 | ja |

## Areal 36 —    NO EFFECT   

- Skala: 4 · Objekter: 5 (entrance ×3 · wall ×2) · Med FCL: 3
- Lokale entrances: id 1, id 255, id 4

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 35 | 4 | nej | `GOTO[Collided 35,4] BITNOTEQ[Shot 30,1] GOTO[Shot 35,4]` |
| 2 | Shot | 35 | 4 | ja | `GOTO[Collided 35,4] BITNOTEQ[Shot 30,1] GOTO[Shot 35,4]` |
| 3 | Collided | 37 | 1 | nej | `GOTO[Collided 37,1] BITNOTEQ[Shot 30,1] GOTO[Shot 37,1]` |
| 3 | Shot | 37 | 1 | ja | `GOTO[Collided 37,1] BITNOTEQ[Shot 30,1] GOTO[Shot 37,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 35 | 3 | Collided | 1 | nej |
| 35 | 3 | Shot | 1 | ja |
| 37 | 2 | Collided | 4 | nej |
| 37 | 2 | Shot | 4 | ja |

## Areal 37 —  YOU DID IT !  

- Skala: 7 · Objekter: 28 (entrance ×8 · cube ×9 · wall ×10 · group ×1) · Med FCL: 14
- Grupper (type 15): obj 18 (1 børn)
- Lokale entrances: id 1, id 255, id 3, id 6, id 8, id 10, id 22, id 23

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 36 | 4 | nej | `GOTO[Collided 36,4] BITNOTEQ[Shot 30,1] GOTO[Shot 36,4]` |
| 2 | Shot | 36 | 4 | ja | `GOTO[Collided 36,4] BITNOTEQ[Shot 30,1] GOTO[Shot 36,4]` |
| 4 | Collided | 38 | 1 | nej | `GOTO[Collided 38,1] BITNOTEQ[Shot 30,1] GOTO[Shot 38,1]` |
| 4 | Shot | 38 | 1 | ja | `GOTO[Collided 38,1] BITNOTEQ[Shot 30,1] GOTO[Shot 38,1]` |
| 5 | Collided | 42 | 1 | nej | `GOTO[Collided 42,1] BITNOTEQ[Shot 30,1] GOTO[Shot 42,1]` |
| 5 | Shot | 42 | 1 | ja | `GOTO[Collided 42,1] BITNOTEQ[Shot 30,1] GOTO[Shot 42,1]` |
| 7 | Collided | 77 | 2 | nej | `GOTO[Collided 77,2] BITNOTEQ[Shot 30,1] GOTO[Shot 77,2]` |
| 7 | Shot | 77 | 2 | ja | `GOTO[Collided 77,2] BITNOTEQ[Shot 30,1] GOTO[Shot 77,2]` |
| 9 | Collided | 44 | 1 | nej | `GOTO[Collided 44,1] BITNOTEQ[Shot 30,1] GOTO[Shot 44,1]` |
| 9 | Shot | 44 | 1 | ja | `GOTO[Collided 44,1] BITNOTEQ[Shot 30,1] GOTO[Shot 44,1]` |
| 20 | Collided | 10 | 27 | nej | `GOTO[Collided 10,27]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 36 | 3 | Collided | 1 | nej |
| 36 | 3 | Shot | 1 | ja |
| 38 | 2 | Collided | 3 | nej |
| 38 | 2 | Shot | 3 | ja |
| 42 | 2 | Collided | 6 | nej |
| 42 | 2 | Shot | 6 | ja |
| 44 | 2 | Collided | 10 | nej |
| 44 | 2 | Shot | 10 | ja |
| 53 | 9 | Collided | 22 | nej |
| 53 | 9 | Collided | 23 | nej |
| 68 | 11 | Collided | 22 | nej |
| 68 | 11 | Collided | 23 | nej |
| 77 | 4 | Collided | 8 | nej |
| 77 | 4 | Shot | 8 | ja |

## Areal 38 —   WAY BLOCKED  

- Skala: 4 · Objekter: 5 (entrance ×3 · wall ×2) · Med FCL: 3
- Lokale entrances: id 1, id 255, id 4

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 37 | 3 | nej | `GOTO[Collided 37,3] BITNOTEQ[Shot 30,1] GOTO[Shot 37,3]` |
| 2 | Shot | 37 | 3 | ja | `GOTO[Collided 37,3] BITNOTEQ[Shot 30,1] GOTO[Shot 37,3]` |
| 3 | Collided | 39 | 1 | nej | `GOTO[Collided 39,1] BITNOTEQ[Shot 30,1] GOTO[Shot 39,1]` |
| 3 | Shot | 39 | 1 | ja | `GOTO[Collided 39,1] BITNOTEQ[Shot 30,1] GOTO[Shot 39,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 37 | 4 | Collided | 1 | nej |
| 37 | 4 | Shot | 1 | ja |
| 39 | 2 | Collided | 4 | nej |
| 39 | 2 | Shot | 4 | ja |

## Areal 39 —  OUT OF REACH  

- Skala: 7 · Objekter: 11 (entrance ×5 · cube ×1 · wall ×4 · pyramid ×1) · Med FCL: 7
- Lokale entrances: id 1, id 255, id 3, id 6, id 8

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 38 | 4 | nej | `GOTO[Collided 38,4] BITNOTEQ[Shot 30,1] GOTO[Shot 38,4]` |
| 2 | Shot | 38 | 4 | ja | `GOTO[Collided 38,4] BITNOTEQ[Shot 30,1] GOTO[Shot 38,4]` |
| 4 | Collided | 40 | 1 | nej | `GOTO[Collided 40,1] BITNOTEQ[Shot 30,1] GOTO[Shot 40,1]` |
| 4 | Shot | 40 | 1 | ja | `GOTO[Collided 40,1] BITNOTEQ[Shot 30,1] GOTO[Shot 40,1]` |
| 5 | Collided | 6 | 4 | nej | `GOTO[Collided 6,4] BITNOTEQ[Shot 30,1] GOTO[Shot 6,4]` |
| 5 | Shot | 6 | 4 | ja | `GOTO[Collided 6,4] BITNOTEQ[Shot 30,1] GOTO[Shot 6,4]` |
| 7 | Collided | 6 | 8 | nej | `GOTO[Collided 6,8] BITNOTEQ[Shot 30,1] GOTO[Shot 6,8]` |
| 7 | Shot | 6 | 8 | ja | `GOTO[Collided 6,8] BITNOTEQ[Shot 30,1] GOTO[Shot 6,8]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 6 | 5 | Collided | 6 | nej |
| 6 | 7 | Collided | 8 | nej |
| 6 | 7 | Shot | 8 | ja |
| 38 | 3 | Collided | 1 | nej |
| 38 | 3 | Shot | 1 | ja |
| 40 | 2 | Collided | 3 | nej |
| 40 | 2 | Shot | 3 | ja |

## Areal 40 —   DOOR TO...   

- Skala: 4 · Objekter: 6 (entrance ×3 · cube ×1 · wall ×2) · Med FCL: 2
- Lokale entrances: id 1, id 255, id 5

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 39 | 3 | nej | `GOTO[Collided 39,3] BITNOTEQ[Shot 30,1] GOTO[Shot 39,3]` |
| 2 | Shot | 39 | 3 | ja | `GOTO[Collided 39,3] BITNOTEQ[Shot 30,1] GOTO[Shot 39,3]` |
| 4 | Collided | 20 | 24 | nej | `GOTO[Collided 20,24] BITNOTEQ[Shot 30,1] GOTO[Shot 20,24]` |
| 4 | Shot | 20 | 24 | ja | `GOTO[Collided 20,24] BITNOTEQ[Shot 30,1] GOTO[Shot 20,24]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 20 | 19 | Collided | 5 | nej |
| 39 | 4 | Collided | 1 | nej |
| 39 | 4 | Shot | 1 | ja |

## Areal 41 —    BRILLIANT   

- Skala: 4 · Objekter: 6 (entrance ×3 · cube ×1 · wall ×2) · Med FCL: 2
- Lokale entrances: id 1, id 255, id 5

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 3 | Collided | 33 | 5 | nej | `GOTO[Collided 33,5] BITNOTEQ[Shot 30,1] GOTO[Shot 33,5]` |
| 3 | Shot | 33 | 5 | ja | `GOTO[Collided 33,5] BITNOTEQ[Shot 30,1] GOTO[Shot 33,5]` |
| 4 | Collided | 20 | 23 | nej | `GOTO[Collided 20,23] BITNOTEQ[Shot 30,1] GOTO[Shot 20,23]` |
| 4 | Shot | 20 | 23 | ja | `GOTO[Collided 20,23] BITNOTEQ[Shot 30,1] GOTO[Shot 20,23]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 20 | 20 | Collided | 5 | nej |
| 20 | 20 | Shot | 5 | ja |
| 33 | 6 | Collided | 1 | nej |
| 33 | 6 | Shot | 1 | ja |

## Areal 42 — CHOMP CHOMP AHH

- Skala: 20 · Objekter: 43 (entrance ×3 · cube ×20 · sensor ×1 · wall ×5 · pyramid ×1 · pyramid ×1 · pyramid ×3 · polygon ×3 · polygon ×2 · polygon ×2 · polygon ×2) · Med FCL: 15
- Sensorer (type 2): obj 125
- Lokale entrances: id 255, id 1, id 41

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 37 | 6 | nej | `GOTO[Collided 37,6] BITNOTEQ[Shot 30,1] GOTO[Shot 37,6]` |
| 2 | Shot | 37 | 6 | ja | `GOTO[Collided 37,6] BITNOTEQ[Shot 30,1] GOTO[Shot 37,6]` |
| 40 | Collided | 77 | 1 | nej | `GOTO[Collided 77,1] BITNOTEQ[Shot 30,1] GOTO[Shot 77,1]` |
| 40 | Shot | 77 | 1 | ja | `GOTO[Collided 77,1] BITNOTEQ[Shot 30,1] GOTO[Shot 77,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 37 | 5 | Collided | 1 | nej |
| 37 | 5 | Shot | 1 | ja |
| 77 | 3 | Collided | 41 | nej |
| 77 | 3 | Shot | 41 | ja |

## Areal 43 —  DRAGON'S LAIR 

- Skala: 16 · Objekter: 38 (entrance ×5 · cube ×19 · sensor ×1 · wall ×5 · pyramid ×6 · polygon ×2) · Med FCL: 4
- Sensorer (type 2): obj 126
- Lokale entrances: id 1, id 255, id 47, id 48, id 6

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 76 | 4 | nej | `GOTO[Collided 76,4] BITNOTEQ[Shot 30,1] GOTO[Shot 76,4]` |
| 2 | Shot | 76 | 4 | ja | `GOTO[Collided 76,4] BITNOTEQ[Shot 30,1] GOTO[Shot 76,4]` |
| 46 | Collided | 78 | 1 | nej | `GOTO[Collided 78,1] BITNOTEQ[Shot 30,1] GOTO[Shot 78,1]` |
| 46 | Shot | 78 | 1 | ja | `GOTO[Collided 78,1] BITNOTEQ[Shot 30,1] GOTO[Shot 78,1]` |
| 38 | Collided | 1 | 58 | nej | `GOTO[Collided 1,58]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 1 | 30 | Collided | 6 | nej |
| 1 | 30 | Shot | 6 | ja |
| 76 | 8 | Collided | 1 | nej |
| 76 | 8 | Shot | 1 | ja |
| 78 | 3 | Collided | 48 | nej |
| 78 | 3 | Shot | 48 | ja |

## Areal 44 — IGOR'S CHAMBER 

- Skala: 16 · Objekter: 46 (entrance ×11 · cube ×26 · wall ×2 · polygon ×2 · polygon ×5) · Med FCL: 4
- Lokale entrances: id 1, id 255, id 4, id 34, id 35, id 36, id 37, id 38, id 39, id 40, id 47

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 37 | 10 | nej | `GOTO[Collided 37,10] BITNOTEQ[Shot 30,1] GOTO[Shot 37,10]` |
| 2 | Shot | 37 | 10 | ja | `GOTO[Collided 37,10] BITNOTEQ[Shot 30,1] GOTO[Shot 37,10]` |
| 41 | Collided | 44 | 34 | nej | `INVIS[Collided 46,0] VIS[Collided 3,0] INVIS[Collided 45,10] VIS[Collided 45,2] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,39] SCREEN[Collided 0,0] INVIS[Collided 44,3] VIS[Collided 44,46] INVIS[Collided 45,2] VIS[Collided 45,10] BITNOTEQ[Collided 28,0] SETBIT[Collided 28,0] ADDVAR[Collided 61,20000]` |
| 41 | Collided | 44 | 35 | nej | `INVIS[Collided 46,0] VIS[Collided 3,0] INVIS[Collided 45,10] VIS[Collided 45,2] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,39] SCREEN[Collided 0,0] INVIS[Collided 44,3] VIS[Collided 44,46] INVIS[Collided 45,2] VIS[Collided 45,10] BITNOTEQ[Collided 28,0] SETBIT[Collided 28,0] ADDVAR[Collided 61,20000]` |
| 41 | Collided | 44 | 36 | nej | `INVIS[Collided 46,0] VIS[Collided 3,0] INVIS[Collided 45,10] VIS[Collided 45,2] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,39] SCREEN[Collided 0,0] INVIS[Collided 44,3] VIS[Collided 44,46] INVIS[Collided 45,2] VIS[Collided 45,10] BITNOTEQ[Collided 28,0] SETBIT[Collided 28,0] ADDVAR[Collided 61,20000]` |
| 41 | Collided | 44 | 37 | nej | `INVIS[Collided 46,0] VIS[Collided 3,0] INVIS[Collided 45,10] VIS[Collided 45,2] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,39] SCREEN[Collided 0,0] INVIS[Collided 44,3] VIS[Collided 44,46] INVIS[Collided 45,2] VIS[Collided 45,10] BITNOTEQ[Collided 28,0] SETBIT[Collided 28,0] ADDVAR[Collided 61,20000]` |
| 41 | Collided | 44 | 38 | nej | `INVIS[Collided 46,0] VIS[Collided 3,0] INVIS[Collided 45,10] VIS[Collided 45,2] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,39] SCREEN[Collided 0,0] INVIS[Collided 44,3] VIS[Collided 44,46] INVIS[Collided 45,2] VIS[Collided 45,10] BITNOTEQ[Collided 28,0] SETBIT[Collided 28,0] ADDVAR[Collided 61,20000]` |
| 41 | Collided | 44 | 39 | nej | `INVIS[Collided 46,0] VIS[Collided 3,0] INVIS[Collided 45,10] VIS[Collided 45,2] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,39] SCREEN[Collided 0,0] INVIS[Collided 44,3] VIS[Collided 44,46] INVIS[Collided 45,2] VIS[Collided 45,10] BITNOTEQ[Collided 28,0] SETBIT[Collided 28,0] ADDVAR[Collided 61,20000]` |
| 41 | Collided | 44 | 40 | nej | `INVIS[Collided 46,0] VIS[Collided 3,0] INVIS[Collided 45,10] VIS[Collided 45,2] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,39] SCREEN[Collided 0,0] INVIS[Collided 44,3] VIS[Collided 44,46] INVIS[Collided 45,2] VIS[Collided 45,10] BITNOTEQ[Collided 28,0] SETBIT[Collided 28,0] ADDVAR[Collided 61,20000]` |
| 41 | Collided | 45 | 3 | nej | `INVIS[Collided 46,0] VIS[Collided 3,0] INVIS[Collided 45,10] VIS[Collided 45,2] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,39] SCREEN[Collided 0,0] INVIS[Collided 44,3] VIS[Collided 44,46] INVIS[Collided 45,2] VIS[Collided 45,10] BITNOTEQ[Collided 28,0] SETBIT[Collided 28,0] ADDVAR[Collided 61,20000]` |
| 41 | Collided | 45 | 4 | nej | `INVIS[Collided 46,0] VIS[Collided 3,0] INVIS[Collided 45,10] VIS[Collided 45,2] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,39] SCREEN[Collided 0,0] INVIS[Collided 44,3] VIS[Collided 44,46] INVIS[Collided 45,2] VIS[Collided 45,10] BITNOTEQ[Collided 28,0] SETBIT[Collided 28,0] ADDVAR[Collided 61,20000]` |
| 41 | Collided | 45 | 5 | nej | `INVIS[Collided 46,0] VIS[Collided 3,0] INVIS[Collided 45,10] VIS[Collided 45,2] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,39] SCREEN[Collided 0,0] INVIS[Collided 44,3] VIS[Collided 44,46] INVIS[Collided 45,2] VIS[Collided 45,10] BITNOTEQ[Collided 28,0] SETBIT[Collided 28,0] ADDVAR[Collided 61,20000]` |
| 41 | Collided | 45 | 6 | nej | `INVIS[Collided 46,0] VIS[Collided 3,0] INVIS[Collided 45,10] VIS[Collided 45,2] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,39] SCREEN[Collided 0,0] INVIS[Collided 44,3] VIS[Collided 44,46] INVIS[Collided 45,2] VIS[Collided 45,10] BITNOTEQ[Collided 28,0] SETBIT[Collided 28,0] ADDVAR[Collided 61,20000]` |
| 41 | Collided | 45 | 7 | nej | `INVIS[Collided 46,0] VIS[Collided 3,0] INVIS[Collided 45,10] VIS[Collided 45,2] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,39] SCREEN[Collided 0,0] INVIS[Collided 44,3] VIS[Collided 44,46] INVIS[Collided 45,2] VIS[Collided 45,10] BITNOTEQ[Collided 28,0] SETBIT[Collided 28,0] ADDVAR[Collided 61,20000]` |
| 41 | Collided | 45 | 8 | nej | `INVIS[Collided 46,0] VIS[Collided 3,0] INVIS[Collided 45,10] VIS[Collided 45,2] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,39] SCREEN[Collided 0,0] INVIS[Collided 44,3] VIS[Collided 44,46] INVIS[Collided 45,2] VIS[Collided 45,10] BITNOTEQ[Collided 28,0] SETBIT[Collided 28,0] ADDVAR[Collided 61,20000]` |
| 41 | Collided | 45 | 39 | nej | `INVIS[Collided 46,0] VIS[Collided 3,0] INVIS[Collided 45,10] VIS[Collided 45,2] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,39] SCREEN[Collided 0,0] INVIS[Collided 44,3] VIS[Collided 44,46] INVIS[Collided 45,2] VIS[Collided 45,10] BITNOTEQ[Collided 28,0] SETBIT[Collided 28,0] ADDVAR[Collided 61,20000]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 37 | 9 | Collided | 1 | nej |
| 37 | 9 | Shot | 1 | ja |
| 44 | 41 | Collided | 34 | nej |
| 44 | 41 | Collided | 35 | nej |
| 44 | 41 | Collided | 36 | nej |
| 44 | 41 | Collided | 37 | nej |
| 44 | 41 | Collided | 38 | nej |
| 44 | 41 | Collided | 39 | nej |
| 44 | 41 | Collided | 40 | nej |
| 45 | 9 | Collided | 40 | nej |
| 45 | 9 | Collided | 39 | nej |
| 45 | 9 | Collided | 38 | nej |
| 45 | 9 | Collided | 37 | nej |
| 45 | 9 | Collided | 36 | nej |
| 45 | 9 | Collided | 35 | nej |
| 45 | 9 | Collided | 34 | nej |
| 45 | 9 | Collided | 47 | nej |

## Areal 45 —   LEFT ATRIUM  

- Skala: 16 · Objekter: 40 (entrance ×9 · cube ×16 · wall ×4 · pyramid ×5 · pyramid ×5 · polygon ×1) · Med FCL: 16
- Nøgler: obj 35 → nøgle 6
- Lokale entrances: id 1, id 255, id 3, id 4, id 5, id 6, id 7, id 8, id 39

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 9 | Collided | 45 | 8 | nej | `INVIS[Collided 10,0] VIS[Collided 2,0] INVIS[Collided 44,46] VIS[Collided 44,3] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,47] SCREEN[Collided 0,0] INVIS[Collided 45,2] VIS[Collided 45,10] INVIS[Collided 44,3] VIS[Collided 44,46]` |
| 9 | Collided | 45 | 7 | nej | `INVIS[Collided 10,0] VIS[Collided 2,0] INVIS[Collided 44,46] VIS[Collided 44,3] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,47] SCREEN[Collided 0,0] INVIS[Collided 45,2] VIS[Collided 45,10] INVIS[Collided 44,3] VIS[Collided 44,46]` |
| 9 | Collided | 45 | 6 | nej | `INVIS[Collided 10,0] VIS[Collided 2,0] INVIS[Collided 44,46] VIS[Collided 44,3] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,47] SCREEN[Collided 0,0] INVIS[Collided 45,2] VIS[Collided 45,10] INVIS[Collided 44,3] VIS[Collided 44,46]` |
| 9 | Collided | 45 | 5 | nej | `INVIS[Collided 10,0] VIS[Collided 2,0] INVIS[Collided 44,46] VIS[Collided 44,3] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,47] SCREEN[Collided 0,0] INVIS[Collided 45,2] VIS[Collided 45,10] INVIS[Collided 44,3] VIS[Collided 44,46]` |
| 9 | Collided | 45 | 4 | nej | `INVIS[Collided 10,0] VIS[Collided 2,0] INVIS[Collided 44,46] VIS[Collided 44,3] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,47] SCREEN[Collided 0,0] INVIS[Collided 45,2] VIS[Collided 45,10] INVIS[Collided 44,3] VIS[Collided 44,46]` |
| 9 | Collided | 45 | 3 | nej | `INVIS[Collided 10,0] VIS[Collided 2,0] INVIS[Collided 44,46] VIS[Collided 44,3] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,47] SCREEN[Collided 0,0] INVIS[Collided 45,2] VIS[Collided 45,10] INVIS[Collided 44,3] VIS[Collided 44,46]` |
| 9 | Collided | 44 | 40 | nej | `INVIS[Collided 10,0] VIS[Collided 2,0] INVIS[Collided 44,46] VIS[Collided 44,3] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,47] SCREEN[Collided 0,0] INVIS[Collided 45,2] VIS[Collided 45,10] INVIS[Collided 44,3] VIS[Collided 44,46]` |
| 9 | Collided | 44 | 39 | nej | `INVIS[Collided 10,0] VIS[Collided 2,0] INVIS[Collided 44,46] VIS[Collided 44,3] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,47] SCREEN[Collided 0,0] INVIS[Collided 45,2] VIS[Collided 45,10] INVIS[Collided 44,3] VIS[Collided 44,46]` |
| 9 | Collided | 44 | 38 | nej | `INVIS[Collided 10,0] VIS[Collided 2,0] INVIS[Collided 44,46] VIS[Collided 44,3] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,47] SCREEN[Collided 0,0] INVIS[Collided 45,2] VIS[Collided 45,10] INVIS[Collided 44,3] VIS[Collided 44,46]` |
| 9 | Collided | 44 | 37 | nej | `INVIS[Collided 10,0] VIS[Collided 2,0] INVIS[Collided 44,46] VIS[Collided 44,3] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,47] SCREEN[Collided 0,0] INVIS[Collided 45,2] VIS[Collided 45,10] INVIS[Collided 44,3] VIS[Collided 44,46]` |
| 9 | Collided | 44 | 36 | nej | `INVIS[Collided 10,0] VIS[Collided 2,0] INVIS[Collided 44,46] VIS[Collided 44,3] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,47] SCREEN[Collided 0,0] INVIS[Collided 45,2] VIS[Collided 45,10] INVIS[Collided 44,3] VIS[Collided 44,46]` |
| 9 | Collided | 44 | 35 | nej | `INVIS[Collided 10,0] VIS[Collided 2,0] INVIS[Collided 44,46] VIS[Collided 44,3] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,47] SCREEN[Collided 0,0] INVIS[Collided 45,2] VIS[Collided 45,10] INVIS[Collided 44,3] VIS[Collided 44,46]` |
| 9 | Collided | 44 | 34 | nej | `INVIS[Collided 10,0] VIS[Collided 2,0] INVIS[Collided 44,46] VIS[Collided 44,3] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,47] SCREEN[Collided 0,0] INVIS[Collided 45,2] VIS[Collided 45,10] INVIS[Collided 44,3] VIS[Collided 44,46]` |
| 9 | Collided | 44 | 47 | nej | `INVIS[Collided 10,0] VIS[Collided 2,0] INVIS[Collided 44,46] VIS[Collided 44,3] GOTO[Collided 45,8] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,7] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,6] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,5] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,4] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 45,3] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,40] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,39] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,38] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,37] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,36] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,35] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,34] SCREEN[Collided 0,0] REDRAW[Collided 0,0] GOTO[Collided 44,47] SCREEN[Collided 0,0] INVIS[Collided 45,2] VIS[Collided 45,10] INVIS[Collided 44,3] VIS[Collided 44,46]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 44 | 41 | Collided | 3 | nej |
| 44 | 41 | Collided | 4 | nej |
| 44 | 41 | Collided | 5 | nej |
| 44 | 41 | Collided | 6 | nej |
| 44 | 41 | Collided | 7 | nej |
| 44 | 41 | Collided | 8 | nej |
| 44 | 41 | Collided | 39 | nej |
| 45 | 9 | Collided | 8 | nej |
| 45 | 9 | Collided | 7 | nej |
| 45 | 9 | Collided | 6 | nej |
| 45 | 9 | Collided | 5 | nej |
| 45 | 9 | Collided | 4 | nej |
| 45 | 9 | Collided | 3 | nej |

## Areal 46 —  WEST PASSAGE  

- Skala: 16 · Objekter: 40 (entrance ×2 · cube ×18 · wall ×2 · pyramid ×6 · pyramid ×6 · polygon ×2 · polygon ×2 · polygon ×2) · Med FCL: 21
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 33 | 8 | nej | `GOTO[Collided 33,8] BITNOTEQ[Shot 30,1] GOTO[Shot 33,8]` |
| 2 | Shot | 33 | 8 | ja | `GOTO[Collided 33,8] BITNOTEQ[Shot 30,1] GOTO[Shot 33,8]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 33 | 7 | Collided | 1 | nej |
| 33 | 7 | Shot | 1 | ja |

## Areal 47 —     STABLES    

- Skala: 16 · Objekter: 45 (entrance ×5 · cube ×16 · wall ×11 · pyramid ×1 · polygon ×9 · polygon ×3) · Med FCL: 9
- Lokale entrances: id 1, id 255, id 4, id 41, id 42

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 33 | 10 | nej | `GOTO[Collided 33,10] BITNOTEQ[Shot 30,1] GOTO[Shot 33,10]` |
| 2 | Shot | 33 | 10 | ja | `GOTO[Collided 33,10] BITNOTEQ[Shot 30,1] GOTO[Shot 33,10]` |
| 3 | Collided | 48 | 1 | ja | `BITNOTEQ[Collided 32,0] GOTO[Collided 48,1] ELSE[Collided 0,0] PRINT[Collided 9,0]` |
| 5 | Collided | 48 | 1 | ja | `BITNOTEQ[Collided 32,1] GOTO[Collided 48,1] ELSE[Collided 0,0] PRINT[Collided 9,0]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 33 | 9 | Collided | 1 | nej |
| 33 | 9 | Shot | 1 | ja |
| 48 | 2 | Collided | 41 | ja |
| 48 | 2 | Collided | 42 | ja |
| 48 | 2 | Shot | 41 | ja |
| 48 | 2 | Shot | 42 | ja |

## Areal 48 —    STAIRWELL   

- Skala: 24 · Objekter: 30 (entrance ×2 · cube ×8 · wall ×10 · pyramid ×2 · pyramid ×2 · polygon ×2 · polygon ×4) · Med FCL: 12
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 47 | 41 | ja | `BITNOTEQ[Collided 32,0] GOTO[Collided 47,41] ELSE[Collided 0,0] GOTO[Collided 47,42] ENDIF[Collided 0,0] BITNOTEQ[Shot 30,1] BITNOTEQ[Shot 32,1] GOTO[Shot 47,41] ELSE[Shot 0,0] GOTO[Shot 47,42] ENDIF[Shot 0,0] ENDIF[Shot 0,0]` |
| 2 | Collided | 47 | 42 | ja | `BITNOTEQ[Collided 32,0] GOTO[Collided 47,41] ELSE[Collided 0,0] GOTO[Collided 47,42] ENDIF[Collided 0,0] BITNOTEQ[Shot 30,1] BITNOTEQ[Shot 32,1] GOTO[Shot 47,41] ELSE[Shot 0,0] GOTO[Shot 47,42] ENDIF[Shot 0,0] ENDIF[Shot 0,0]` |
| 2 | Shot | 47 | 41 | ja | `BITNOTEQ[Collided 32,0] GOTO[Collided 47,41] ELSE[Collided 0,0] GOTO[Collided 47,42] ENDIF[Collided 0,0] BITNOTEQ[Shot 30,1] BITNOTEQ[Shot 32,1] GOTO[Shot 47,41] ELSE[Shot 0,0] GOTO[Shot 47,42] ENDIF[Shot 0,0] ENDIF[Shot 0,0]` |
| 2 | Shot | 47 | 42 | ja | `BITNOTEQ[Collided 32,0] GOTO[Collided 47,41] ELSE[Collided 0,0] GOTO[Collided 47,42] ENDIF[Collided 0,0] BITNOTEQ[Shot 30,1] BITNOTEQ[Shot 32,1] GOTO[Shot 47,41] ELSE[Shot 0,0] GOTO[Shot 47,42] ENDIF[Shot 0,0] ENDIF[Shot 0,0]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 47 | 3 | Collided | 1 | ja |
| 47 | 5 | Collided | 1 | ja |

## Areal 49 —  CASTLE MASTER 

- Skala: 7 · Objekter: 23 (entrance ×6 · cube ×4 · wall ×13) · Med FCL: 14
- Lokale entrances: id 1, id 255, id 4, id 5, id 9, id 10

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 24 | 1 | nej | `GOTO[Collided 24,1] BITNOTEQ[Shot 30,1] GOTO[Shot 24,1]` |
| 2 | Shot | 24 | 1 | ja | `GOTO[Collided 24,1] BITNOTEQ[Shot 30,1] GOTO[Shot 24,1]` |
| 3 | Collided | 50 | 1 | nej | `GOTO[Collided 50,1] BITNOTEQ[Shot 30,1] GOTO[Shot 50,1]` |
| 3 | Shot | 50 | 1 | ja | `GOTO[Collided 50,1] BITNOTEQ[Shot 30,1] GOTO[Shot 50,1]` |
| 6 | Collided | 56 | 1 | nej | `GOTO[Collided 56,1] BITNOTEQ[Shot 30,1] PRINT[Shot 8,0]` |
| 7 | Collided | 57 | 1 | nej | `GOTO[Collided 57,1] BITNOTEQ[Shot 30,1] GOTO[Shot 57,1]` |
| 7 | Shot | 57 | 1 | ja | `GOTO[Collided 57,1] BITNOTEQ[Shot 30,1] GOTO[Shot 57,1]` |
| 8 | Collided | 21 | 26 | nej | `GOTO[Collided 21,26] BITNOTEQ[Shot 30,1] PRINT[Shot 8,0]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 21 | 2 | Collided | 10 | nej |
| 21 | 2 | Shot | 10 | ja |
| 23 | 8 | Shot | 1 | ja |
| 24 | 2 | Collided | 1 | nej |
| 24 | 2 | Shot | 1 | ja |
| 50 | 2 | Collided | 4 | nej |
| 50 | 2 | Shot | 4 | ja |
| 56 | 2 | Collided | 5 | nej |
| 56 | 2 | Shot | 5 | ja |
| 57 | 2 | Collided | 9 | nej |
| 57 | 2 | Shot | 9 | ja |

## Areal 50 —    NO ENTRY    

- Skala: 4 · Objekter: 5 (entrance ×3 · wall ×2) · Med FCL: 3
- Lokale entrances: id 1, id 255, id 4

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 49 | 4 | nej | `GOTO[Collided 49,4] BITNOTEQ[Shot 30,1] GOTO[Shot 49,4]` |
| 2 | Shot | 49 | 4 | ja | `GOTO[Collided 49,4] BITNOTEQ[Shot 30,1] GOTO[Shot 49,4]` |
| 3 | Collided | 51 | 1 | nej | `GOTO[Collided 51,1] BITNOTEQ[Shot 30,1] GOTO[Shot 51,1]` |
| 3 | Shot | 51 | 1 | ja | `GOTO[Collided 51,1] BITNOTEQ[Shot 30,1] GOTO[Shot 51,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 49 | 3 | Collided | 1 | nej |
| 49 | 3 | Shot | 1 | ja |
| 51 | 2 | Collided | 4 | nej |

## Areal 51 —   FATAL FALL   

- Skala: 7 · Objekter: 21 (entrance ×5 · cube ×7 · wall ×7 · group ×2) · Med FCL: 9
- Grupper (type 15): obj 12 (1 børn), obj 18 (1 børn)
- Lokale entrances: id 1, id 255, id 3, id 5, id 8

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 50 | 4 | nej | `GOTO[Collided 50,4] BITNOTEQ[Shot 30,1] PRINT[Shot 8,0]` |
| 4 | Collided | 52 | 1 | nej | `GOTO[Collided 52,1] BITNOTEQ[Shot 30,1] GOTO[Shot 52,1]` |
| 4 | Shot | 52 | 1 | ja | `GOTO[Collided 52,1] BITNOTEQ[Shot 30,1] GOTO[Shot 52,1]` |
| 6 | Collided | 62 | 1 | nej | `GOTO[Collided 62,1] BITNOTEQ[Shot 30,1] GOTO[Shot 62,1]` |
| 6 | Shot | 62 | 1 | ja | `GOTO[Collided 62,1] BITNOTEQ[Shot 30,1] GOTO[Shot 62,1]` |
| 9 | Collided | 64 | 1 | nej | `GOTO[Collided 64,1] BITNOTEQ[Shot 30,1] PRINT[Shot 8,0]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 50 | 3 | Collided | 1 | nej |
| 50 | 3 | Shot | 1 | ja |
| 52 | 2 | Collided | 3 | nej |
| 52 | 2 | Shot | 3 | ja |
| 62 | 2 | Collided | 5 | nej |
| 62 | 2 | Shot | 5 | ja |
| 64 | 2 | Collided | 8 | nej |
| 64 | 2 | Shot | 8 | ja |

## Areal 52 —    NO EFFECT   

- Skala: 4 · Objekter: 5 (entrance ×3 · wall ×2) · Med FCL: 3
- Lokale entrances: id 1, id 255, id 4

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 51 | 3 | nej | `GOTO[Collided 51,3] BITNOTEQ[Shot 30,1] GOTO[Shot 51,3]` |
| 2 | Shot | 51 | 3 | ja | `GOTO[Collided 51,3] BITNOTEQ[Shot 30,1] GOTO[Shot 51,3]` |
| 3 | Collided | 53 | 1 | nej | `GOTO[Collided 53,1] BITNOTEQ[Shot 30,1] GOTO[Shot 53,1]` |
| 3 | Shot | 53 | 1 | ja | `GOTO[Collided 53,1] BITNOTEQ[Shot 30,1] GOTO[Shot 53,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 51 | 4 | Collided | 1 | nej |
| 51 | 4 | Shot | 1 | ja |
| 53 | 2 | Collided | 4 | nej |
| 53 | 2 | Shot | 4 | ja |

## Areal 53 —  YOU DID IT !  

- Skala: 7 · Objekter: 25 (entrance ×7 · cube ×9 · wall ×8 · pyramid ×1) · Med FCL: 14
- Lokale entrances: id 1, id 255, id 3, id 5, id 8, id 11, id 12

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 52 | 4 | nej | `GOTO[Collided 52,4] BITNOTEQ[Shot 30,1] GOTO[Shot 52,4]` |
| 2 | Shot | 52 | 4 | ja | `GOTO[Collided 52,4] BITNOTEQ[Shot 30,1] GOTO[Shot 52,4]` |
| 4 | Collided | 54 | 1 | nej | `GOTO[Collided 54,1] BITNOTEQ[Shot 30,1] GOTO[Shot 54,1]` |
| 4 | Shot | 54 | 1 | ja | `GOTO[Collided 54,1] BITNOTEQ[Shot 30,1] GOTO[Shot 54,1]` |
| 6 | Collided | 60 | 1 | nej | `GOTO[Collided 60,1] BITNOTEQ[Shot 30,1] GOTO[Shot 60,1]` |
| 6 | Shot | 60 | 1 | ja | `GOTO[Collided 60,1] BITNOTEQ[Shot 30,1] GOTO[Shot 60,1]` |
| 7 | Collided | 61 | 1 | nej | `GOTO[Collided 61,1] BITNOTEQ[Shot 30,1] GOTO[Shot 61,1]` |
| 7 | Shot | 61 | 1 | ja | `GOTO[Collided 61,1] BITNOTEQ[Shot 30,1] GOTO[Shot 61,1]` |
| 9 | Collided | 37 | 22 | nej | `GOTO[Collided 37,22] REDRAW[Collided 0,0] GOTO[Collided 37,23] REDRAW[Collided 0,0] GOTO[Collided 10,27]` |
| 9 | Collided | 37 | 23 | nej | `GOTO[Collided 37,22] REDRAW[Collided 0,0] GOTO[Collided 37,23] REDRAW[Collided 0,0] GOTO[Collided 10,27]` |
| 9 | Collided | 10 | 27 | nej | `GOTO[Collided 37,22] REDRAW[Collided 0,0] GOTO[Collided 37,23] REDRAW[Collided 0,0] GOTO[Collided 10,27]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 52 | 3 | Collided | 1 | nej |
| 52 | 3 | Shot | 1 | ja |
| 54 | 2 | Collided | 3 | nej |
| 54 | 2 | Shot | 3 | ja |
| 60 | 2 | Collided | 5 | nej |
| 60 | 2 | Shot | 5 | ja |
| 61 | 2 | Collided | 8 | nej |
| 61 | 2 | Shot | 8 | ja |
| 68 | 11 | Collided | 11 | nej |
| 68 | 11 | Collided | 12 | nej |

## Areal 54 —   WAY BLOCKED  

- Skala: 4 · Objekter: 5 (entrance ×3 · wall ×2) · Med FCL: 3
- Lokale entrances: id 1, id 255, id 4

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 53 | 3 | nej | `GOTO[Collided 53,3] BITNOTEQ[Shot 30,1] GOTO[Shot 53,3]` |
| 2 | Shot | 53 | 3 | ja | `GOTO[Collided 53,3] BITNOTEQ[Shot 30,1] GOTO[Shot 53,3]` |
| 3 | Collided | 55 | 1 | nej | `GOTO[Collided 55,1] BITNOTEQ[Shot 30,1] GOTO[Shot 55,1]` |
| 3 | Shot | 55 | 1 | ja | `GOTO[Collided 55,1] BITNOTEQ[Shot 30,1] GOTO[Shot 55,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 53 | 4 | Collided | 1 | nej |
| 53 | 4 | Shot | 1 | ja |
| 55 | 2 | Collided | 4 | nej |
| 55 | 2 | Shot | 4 | ja |

## Areal 55 —  OUT OF REACH  

- Skala: 7 · Objekter: 9 (entrance ×4 · cube ×1 · wall ×3 · group ×1) · Med FCL: 4
- Grupper (type 15): obj 8 (1 børn)
- Lokale entrances: id 1, id 255, id 4, id 5

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 54 | 4 | nej | `GOTO[Collided 54,4] BITNOTEQ[Shot 30,1] GOTO[Shot 54,4]` |
| 2 | Shot | 54 | 4 | ja | `GOTO[Collided 54,4] BITNOTEQ[Shot 30,1] GOTO[Shot 54,4]` |
| 3 | Collided | 56 | 4 | nej | `GOTO[Collided 56,4] BITNOTEQ[Shot 30,1] GOTO[Shot 56,4]` |
| 3 | Shot | 56 | 4 | ja | `GOTO[Collided 56,4] BITNOTEQ[Shot 30,1] GOTO[Shot 56,4]` |
| 6 | Collided | 59 | 1 | nej | `GOTO[Collided 59,1] BITNOTEQ[Shot 30,1] GOTO[Shot 59,1]` |
| 6 | Shot | 59 | 1 | ja | `GOTO[Collided 59,1] BITNOTEQ[Shot 30,1] GOTO[Shot 59,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 54 | 3 | Collided | 1 | nej |
| 54 | 3 | Shot | 1 | ja |
| 56 | 3 | Collided | 4 | nej |
| 56 | 3 | Shot | 4 | ja |
| 59 | 2 | Collided | 5 | nej |

## Areal 56 — NOT ENOUGH ROOM

- Skala: 4 · Objekter: 6 (entrance ×3 · wall ×2 · pyramid ×1) · Med FCL: 3
- Lokale entrances: id 1, id 255, id 4

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 49 | 5 | nej | `GOTO[Collided 49,5] BITNOTEQ[Shot 30,1] GOTO[Shot 49,5]` |
| 2 | Shot | 49 | 5 | ja | `GOTO[Collided 49,5] BITNOTEQ[Shot 30,1] GOTO[Shot 49,5]` |
| 3 | Collided | 55 | 4 | nej | `GOTO[Collided 55,4] BITNOTEQ[Shot 30,1] GOTO[Shot 55,4]` |
| 3 | Shot | 55 | 4 | ja | `GOTO[Collided 55,4] BITNOTEQ[Shot 30,1] GOTO[Shot 55,4]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 49 | 6 | Collided | 1 | nej |
| 55 | 3 | Collided | 4 | nej |
| 55 | 3 | Shot | 4 | ja |

## Areal 57 —  S.EAST TOWER  

- Skala: 16 · Objekter: 49 (entrance ×2 · cube ×30 · wall ×3 · pyramid ×2 · polygon ×10 · polygon ×2) · Med FCL: 4
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 49 | 9 | nej | `GOTO[Collided 49,9] BITNOTEQ[Shot 30,1] GOTO[Shot 49,9]` |
| 2 | Shot | 49 | 9 | ja | `GOTO[Collided 49,9] BITNOTEQ[Shot 30,1] GOTO[Shot 49,9]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 49 | 7 | Collided | 1 | nej |
| 49 | 7 | Shot | 1 | ja |

## Areal 58 —  S.WEST TOWER  

- Skala: 16 · Objekter: 30 (entrance ×2 · cube ×4 · wall ×3 · pyramid ×1 · pyramid ×6 · pyramid ×1 · polygon ×1 · polygon ×12) · Med FCL: 21
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 21 | 27 | nej | `GOTO[Collided 21,27] BITNOTEQ[Shot 30,1] GOTO[Shot 21,27]` |
| 2 | Shot | 21 | 27 | ja | `GOTO[Collided 21,27] BITNOTEQ[Shot 30,1] GOTO[Shot 21,27]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 21 | 3 | Collided | 1 | nej |
| 21 | 3 | Shot | 1 | ja |

## Areal 59 —  N.WEST TOWER  

- Skala: 6 · Objekter: 30 (entrance ×4 · cube ×10 · wall ×16) · Med FCL: 5
- Lokale entrances: id 255, id 24, id 26, id 1

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 55 | 5 | nej | `GOTO[Collided 55,5] BITNOTEQ[Shot 30,1] PRINT[Shot 8,0]` |
| 25 | Collided | 70 | 6 | nej | `GOTO[Collided 70,6] BITNOTEQ[Shot 30,1] GOTO[Shot 70,6]` |
| 25 | Shot | 70 | 6 | ja | `GOTO[Collided 70,6] BITNOTEQ[Shot 30,1] GOTO[Shot 70,6]` |
| 27 | Collided | 70 | 7 | nej | `GOTO[Collided 70,7] BITNOTEQ[Shot 30,1] GOTO[Shot 70,7]` |
| 27 | Shot | 70 | 7 | ja | `GOTO[Collided 70,7] BITNOTEQ[Shot 30,1] GOTO[Shot 70,7]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 55 | 6 | Collided | 1 | nej |
| 55 | 6 | Shot | 1 | ja |
| 70 | 5 | Collided | 24 | nej |
| 70 | 5 | Shot | 24 | ja |
| 70 | 8 | Collided | 26 | nej |
| 70 | 8 | Shot | 26 | ja |

## Areal 60 — THE DOOR OPENS 

- Skala: 8 · Objekter: 35 (entrance ×4 · cube ×10 · wall ×4 · pyramid ×4 · pyramid ×4 · polygon ×9) · Med FCL: 25
- Lokale entrances: id 1, id 255, id 6, id 7

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 53 | 5 | nej | `GOTO[Collided 53,5] BITNOTEQ[Shot 30,1] GOTO[Shot 53,5]` |
| 2 | Shot | 53 | 5 | ja | `GOTO[Collided 53,5] BITNOTEQ[Shot 30,1] GOTO[Shot 53,5]` |
| 3 | Shot | 19 | 50 | ja | `BITNOTEQ[Shot 30,1] VARNOTEQ[Shot 30,0] INVISQ[Shot 19,16] GOTO[Shot 19,50]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 53 | 6 | Collided | 1 | nej |
| 53 | 6 | Shot | 1 | ja |

## Areal 61 — THE DOOR CLOSES

- Skala: 8 · Objekter: 23 (entrance ×2 · cube ×13 · wall ×1 · pyramid ×3 · pyramid ×3 · polygon ×1) · Med FCL: 2
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 53 | 8 | nej | `GOTO[Collided 53,8] BITNOTEQ[Shot 30,1] GOTO[Shot 53,8]` |
| 2 | Shot | 53 | 8 | ja | `GOTO[Collided 53,8] BITNOTEQ[Shot 30,1] GOTO[Shot 53,8]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 53 | 7 | Collided | 1 | nej |
| 53 | 7 | Shot | 1 | ja |

## Areal 62 —      CLICK     

- Skala: 16 · Objekter: 38 (entrance ×4 · cube ×28 · sensor ×1 · wall ×4 · pyramid ×1) · Med FCL: 6
- Sensorer (type 2): obj 125
- Lokale entrances: id 1, id 255, id 4, id 5

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 51 | 5 | nej | `GOTO[Collided 51,5] BITNOTEQ[Shot 30,1] GOTO[Shot 51,5]` |
| 2 | Shot | 51 | 5 | ja | `GOTO[Collided 51,5] BITNOTEQ[Shot 30,1] GOTO[Shot 51,5]` |
| 3 | Collided | 63 | 1 | nej | `GOTO[Collided 63,1]` |
| 6 | Collided | 82 | 227 | nej | `GOTO[Collided 82,227] BITNOTEQ[Shot 30,1] GOTO[Shot 82,227]` |
| 6 | Shot | 82 | 227 | ja | `GOTO[Collided 82,227] BITNOTEQ[Shot 30,1] GOTO[Shot 82,227]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 51 | 6 | Collided | 1 | nej |
| 51 | 6 | Shot | 1 | ja |
| 63 | 2 | Collided | 4 | nej |
| 63 | 2 | Shot | 4 | ja |
| 82 | 4 | Collided | 5 | nej |
| 82 | 4 | Shot | 5 | ja |

## Areal 63 — YOU HEAR A CRY 

- Skala: 16 · Objekter: 43 (entrance ×2 · cube ×28 · wall ×2 · polygon ×4 · polygon ×5 · group ×2) · Med FCL: 8
- Grupper (type 15): obj 16 (3 børn), obj 23 (2 børn)
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 62 | 4 | nej | `GOTO[Collided 62,4] VARNOTEQ[Shot 30,0] BITNOTEQ[Shot 30,1] GOTO[Shot 62,4]` |
| 2 | Shot | 62 | 4 | ja | `GOTO[Collided 62,4] VARNOTEQ[Shot 30,0] BITNOTEQ[Shot 30,1] GOTO[Shot 62,4]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 62 | 3 | Collided | 1 | nej |

## Areal 64 —  SOUTH PASSAGE 

- Skala: 8 · Objekter: 47 (entrance ×2 · cube ×25 · wall ×4 · pyramid ×11 · pyramid ×3 · polygon ×2) · Med FCL: 21
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 51 | 8 | nej | `GOTO[Collided 51,8] BITNOTEQ[Shot 30,1] GOTO[Shot 51,8]` |
| 2 | Shot | 51 | 8 | ja | `GOTO[Collided 51,8] BITNOTEQ[Shot 30,1] GOTO[Shot 51,8]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 51 | 9 | Collided | 1 | nej |

## Areal 65 —  CASTLE MASTER 

- Skala: 7 · Objekter: 44 (entrance ×6 · cube ×16 · wall ×15 · pyramid ×1 · pyramid ×1 · polygon ×4 · group ×1) · Med FCL: 21
- Grupper (type 15): obj 25 (2 børn)
- Lokale entrances: id 1, id 255, id 4, id 5, id 10, id 8

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 24 | 7 | nej | `GOTO[Collided 24,7] BITNOTEQ[Shot 30,1] GOTO[Shot 24,7]` |
| 2 | Shot | 24 | 7 | ja | `GOTO[Collided 24,7] BITNOTEQ[Shot 30,1] GOTO[Shot 24,7]` |
| 3 | Collided | 66 | 1 | nej | `GOTO[Collided 66,1] BITNOTEQ[Shot 30,1] GOTO[Shot 66,1]` |
| 3 | Shot | 66 | 1 | ja | `GOTO[Collided 66,1] BITNOTEQ[Shot 30,1] GOTO[Shot 66,1]` |
| 6 | Collided | 71 | 1 | nej | `GOTO[Collided 71,1]` |
| 7 | Collided | 18 | 1 | nej | `GOTO[Collided 18,1] BITNOTEQ[Shot 30,1] GOTO[Shot 18,1]` |
| 7 | Shot | 18 | 1 | ja | `GOTO[Collided 18,1] BITNOTEQ[Shot 30,1] GOTO[Shot 18,1]` |
| 9 | Collided | 73 | 1 | nej | `GOTO[Collided 73,1] BITNOTEQ[Shot 30,1] GOTO[Shot 73,1]` |
| 9 | Shot | 73 | 1 | ja | `GOTO[Collided 73,1] BITNOTEQ[Shot 30,1] GOTO[Shot 73,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 1 | 37 | Shot | 1 | nej |
| 18 | 2 | Collided | 8 | nej |
| 18 | 2 | Shot | 8 | ja |
| 24 | 6 | Collided | 1 | nej |
| 24 | 6 | Shot | 1 | ja |
| 66 | 2 | Collided | 4 | nej |
| 66 | 2 | Shot | 4 | ja |
| 71 | 2 | Collided | 5 | nej |
| 73 | 2 | Collided | 10 | nej |
| 73 | 2 | Shot | 10 | ja |

## Areal 66 —    NO ENTRY    

- Skala: 4 · Objekter: 7 (entrance ×3 · wall ×4) · Med FCL: 5
- Lokale entrances: id 1, id 255, id 4

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 65 | 4 | nej | `GOTO[Collided 65,4] BITNOTEQ[Shot 30,1] GOTO[Shot 65,4]` |
| 2 | Shot | 65 | 4 | ja | `GOTO[Collided 65,4] BITNOTEQ[Shot 30,1] GOTO[Shot 65,4]` |
| 3 | Collided | 67 | 1 | nej | `GOTO[Collided 67,1] BITNOTEQ[Shot 30,1] GOTO[Shot 67,1]` |
| 3 | Shot | 67 | 1 | ja | `GOTO[Collided 67,1] BITNOTEQ[Shot 30,1] GOTO[Shot 67,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 65 | 3 | Collided | 1 | nej |
| 65 | 3 | Shot | 1 | ja |
| 67 | 2 | Collided | 4 | nej |
| 67 | 2 | Shot | 4 | ja |

## Areal 67 —   FATAL FALL   

- Skala: 7 · Objekter: 24 (entrance ×4 · cube ×9 · wall ×9 · polygon ×1 · group ×1) · Med FCL: 11
- Grupper (type 15): obj 9 (1 børn)
- Lokale entrances: id 1, id 255, id 3, id 6

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 66 | 4 | nej | `GOTO[Collided 66,4] BITNOTEQ[Shot 30,1] GOTO[Shot 66,4]` |
| 2 | Shot | 66 | 4 | ja | `GOTO[Collided 66,4] BITNOTEQ[Shot 30,1] GOTO[Shot 66,4]` |
| 4 | Collided | 72 | 3 | nej | `GOTO[Collided 72,3] BITNOTEQ[Shot 30,1] PRINT[Shot 8,0]` |
| 5 | Collided | 75 | 1 | nej | `GOTO[Collided 75,1] BITNOTEQ[Shot 30,1] GOTO[Shot 75,1]` |
| 5 | Shot | 75 | 1 | ja | `GOTO[Collided 75,1] BITNOTEQ[Shot 30,1] GOTO[Shot 75,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 1 | 50 | Shot | 1 | nej |
| 66 | 3 | Collided | 1 | nej |
| 66 | 3 | Shot | 1 | ja |
| 72 | 4 | Collided | 3 | nej |
| 72 | 4 | Shot | 3 | ja |
| 75 | 2 | Collided | 6 | nej |
| 75 | 2 | Shot | 6 | ja |

## Areal 68 —  YOU DID IT !  

- Skala: 7 · Objekter: 13 (entrance ×6 · cube ×1 · wall ×6) · Med FCL: 8
- Lokale entrances: id 1, id 255, id 3, id 6, id 7, id 8

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 72 | 1 | nej | `GOTO[Collided 72,1] BITNOTEQ[Shot 30,1] GOTO[Shot 72,1]` |
| 2 | Shot | 72 | 1 | ja | `GOTO[Collided 72,1] BITNOTEQ[Shot 30,1] GOTO[Shot 72,1]` |
| 4 | Collided | 69 | 1 | nej | `GOTO[Collided 69,1] BITNOTEQ[Shot 30,1] GOTO[Shot 69,1]` |
| 4 | Shot | 69 | 1 | ja | `GOTO[Collided 69,1] BITNOTEQ[Shot 30,1] GOTO[Shot 69,1]` |
| 5 | Collided | 2 | 42 | nej | `GOTO[Collided 2,42] BITNOTEQ[Shot 30,1] GOTO[Shot 2,42]` |
| 5 | Shot | 2 | 42 | ja | `GOTO[Collided 2,42] BITNOTEQ[Shot 30,1] GOTO[Shot 2,42]` |
| 9 | Collided | 76 | 1 | nej | `GOTO[Collided 76,1] BITNOTEQ[Shot 30,1] GOTO[Shot 76,1]` |
| 9 | Shot | 76 | 1 | ja | `GOTO[Collided 76,1] BITNOTEQ[Shot 30,1] GOTO[Shot 76,1]` |
| 10 | Collided | 76 | 2 | nej | `GOTO[Collided 76,2] BITNOTEQ[Shot 30,1] GOTO[Shot 76,2]` |
| 10 | Shot | 76 | 2 | ja | `GOTO[Collided 76,2] BITNOTEQ[Shot 30,1] GOTO[Shot 76,2]` |
| 11 | Collided | 53 | 11 | nej | `GOTO[Collided 53,11] REDRAW[Collided 0,0] GOTO[Collided 53,12] REDRAW[Collided 0,0] GOTO[Collided 37,22] REDRAW[Collided 0,0] GOTO[Collided 37,23] REDRAW[Collided 0,0] GOTO[Collided 10,27] REDRAW[Collided 0,0]` |
| 11 | Collided | 53 | 12 | nej | `GOTO[Collided 53,11] REDRAW[Collided 0,0] GOTO[Collided 53,12] REDRAW[Collided 0,0] GOTO[Collided 37,22] REDRAW[Collided 0,0] GOTO[Collided 37,23] REDRAW[Collided 0,0] GOTO[Collided 10,27] REDRAW[Collided 0,0]` |
| 11 | Collided | 37 | 22 | nej | `GOTO[Collided 53,11] REDRAW[Collided 0,0] GOTO[Collided 53,12] REDRAW[Collided 0,0] GOTO[Collided 37,22] REDRAW[Collided 0,0] GOTO[Collided 37,23] REDRAW[Collided 0,0] GOTO[Collided 10,27] REDRAW[Collided 0,0]` |
| 11 | Collided | 37 | 23 | nej | `GOTO[Collided 53,11] REDRAW[Collided 0,0] GOTO[Collided 53,12] REDRAW[Collided 0,0] GOTO[Collided 37,22] REDRAW[Collided 0,0] GOTO[Collided 37,23] REDRAW[Collided 0,0] GOTO[Collided 10,27] REDRAW[Collided 0,0]` |
| 11 | Collided | 10 | 27 | nej | `GOTO[Collided 53,11] REDRAW[Collided 0,0] GOTO[Collided 53,12] REDRAW[Collided 0,0] GOTO[Collided 37,22] REDRAW[Collided 0,0] GOTO[Collided 37,23] REDRAW[Collided 0,0] GOTO[Collided 10,27] REDRAW[Collided 0,0]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 2 | 41 | Collided | 6 | nej |
| 2 | 41 | Shot | 6 | ja |
| 69 | 2 | Collided | 3 | nej |
| 69 | 2 | Shot | 3 | ja |
| 72 | 2 | Collided | 1 | nej |
| 72 | 2 | Shot | 1 | ja |
| 76 | 5 | Collided | 7 | nej |
| 76 | 5 | Shot | 7 | ja |
| 76 | 6 | Collided | 8 | nej |
| 76 | 6 | Shot | 8 | ja |

## Areal 69 —   WAY BLOCKED  

- Skala: 4 · Objekter: 5 (entrance ×3 · wall ×2) · Med FCL: 3
- Lokale entrances: id 1, id 255, id 3

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 68 | 3 | nej | `GOTO[Collided 68,3] BITNOTEQ[Shot 30,1] GOTO[Shot 68,3]` |
| 2 | Shot | 68 | 3 | ja | `GOTO[Collided 68,3] BITNOTEQ[Shot 30,1] GOTO[Shot 68,3]` |
| 4 | Collided | 70 | 1 | nej | `GOTO[Collided 70,1] BITNOTEQ[Shot 30,1] GOTO[Shot 70,1]` |
| 4 | Shot | 70 | 1 | ja | `GOTO[Collided 70,1] BITNOTEQ[Shot 30,1] GOTO[Shot 70,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 68 | 4 | Collided | 1 | nej |
| 68 | 4 | Shot | 1 | ja |
| 70 | 2 | Collided | 3 | nej |
| 70 | 2 | Shot | 3 | ja |

## Areal 70 —  OUT OF REACH  

- Skala: 7 · Objekter: 11 (entrance ×5 · wall ×4 · pyramid ×2) · Med FCL: 7
- Lokale entrances: id 1, id 255, id 3, id 6, id 7

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 69 | 3 | nej | `GOTO[Collided 69,3] BITNOTEQ[Shot 30,1] GOTO[Shot 69,3]` |
| 2 | Shot | 69 | 3 | ja | `GOTO[Collided 69,3] BITNOTEQ[Shot 30,1] GOTO[Shot 69,3]` |
| 4 | Collided | 71 | 3 | nej | `GOTO[Collided 71,3] BITNOTEQ[Shot 30,1] GOTO[Shot 71,3]` |
| 4 | Shot | 71 | 3 | ja | `GOTO[Collided 71,3] BITNOTEQ[Shot 30,1] GOTO[Shot 71,3]` |
| 5 | Collided | 59 | 24 | nej | `GOTO[Collided 59,24] BITNOTEQ[Shot 30,1] GOTO[Shot 59,24]` |
| 5 | Shot | 59 | 24 | ja | `GOTO[Collided 59,24] BITNOTEQ[Shot 30,1] GOTO[Shot 59,24]` |
| 8 | Collided | 59 | 26 | nej | `GOTO[Collided 59,26] BITNOTEQ[Shot 30,1] GOTO[Shot 59,26]` |
| 8 | Shot | 59 | 26 | ja | `GOTO[Collided 59,26] BITNOTEQ[Shot 30,1] GOTO[Shot 59,26]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 59 | 25 | Collided | 6 | nej |
| 59 | 25 | Shot | 6 | ja |
| 59 | 27 | Collided | 7 | nej |
| 59 | 27 | Shot | 7 | ja |
| 69 | 4 | Collided | 1 | nej |
| 69 | 4 | Shot | 1 | ja |
| 71 | 4 | Collided | 3 | nej |
| 71 | 4 | Shot | 3 | ja |

## Areal 71 — NOT ENOUGH ROOM

- Skala: 4 · Objekter: 5 (entrance ×3 · wall ×2) · Med FCL: 2
- Lokale entrances: id 1, id 255, id 3

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 65 | 5 | nej | `INVISQ[Collided 65,24] PRINT[Collided 10,0] ELSE[Collided 0,0] GOTO[Collided 65,5]` |
| 4 | Collided | 70 | 3 | nej | `GOTO[Collided 70,3] BITNOTEQ[Shot 30,1] GOTO[Shot 70,3]` |
| 4 | Shot | 70 | 3 | ja | `GOTO[Collided 70,3] BITNOTEQ[Shot 30,1] GOTO[Shot 70,3]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 65 | 6 | Collided | 1 | nej |
| 70 | 4 | Collided | 3 | nej |
| 70 | 4 | Shot | 3 | ja |

## Areal 72 —    NO EFFECT   

- Skala: 4 · Objekter: 5 (entrance ×3 · wall ×2) · Med FCL: 3
- Lokale entrances: id 1, id 255, id 3

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 68 | 1 | nej | `GOTO[Collided 68,1] BITNOTEQ[Shot 30,1] GOTO[Shot 68,1]` |
| 2 | Shot | 68 | 1 | ja | `GOTO[Collided 68,1] BITNOTEQ[Shot 30,1] GOTO[Shot 68,1]` |
| 4 | Collided | 67 | 3 | nej | `GOTO[Collided 67,3] BITNOTEQ[Shot 30,1] GOTO[Shot 67,3]` |
| 4 | Shot | 67 | 3 | ja | `GOTO[Collided 67,3] BITNOTEQ[Shot 30,1] GOTO[Shot 67,3]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 67 | 4 | Collided | 3 | nej |
| 68 | 2 | Collided | 1 | nej |
| 68 | 2 | Shot | 1 | ja |

## Areal 73 — HELP ME HELP ME

- Skala: 16 · Objekter: 57 (entrance ×3 · cube ×10 · sensor ×1 · wall ×9 · pyramid ×5 · pyramid ×3 · pyramid ×1 · pyramid ×1 · polygon ×24) · Med FCL: 7
- Sensorer (type 2): obj 57
- Lokale entrances: id 1, id 255, id 4

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 65 | 10 | nej | `GOTO[Collided 65,10] BITNOTEQ[Shot 30,1] GOTO[Shot 65,10]` |
| 2 | Shot | 65 | 10 | ja | `GOTO[Collided 65,10] BITNOTEQ[Shot 30,1] GOTO[Shot 65,10]` |
| 3 | Collided | 74 | 1 | nej | `GOTO[Collided 74,1] ADDVAR[Collided 61,3000000]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 65 | 9 | Collided | 1 | nej |
| 65 | 9 | Shot | 1 | ja |
| 74 | 2 | Collided | 4 | nej |
| 74 | 2 | Shot | 4 | ja |

## Areal 74 — SHOWS LEVEL NO.

- Skala: 16 · Objekter: 3 (entrance ×2 · wall ×1) · Med FCL: 1
- **VIND-areal** (Castle Master vindes ved at træde ind her).
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 73 | 4 | nej | `GOTO[Collided 73,4] BITNOTEQ[Shot 30,1] GOTO[Shot 73,4]` |
| 2 | Shot | 73 | 4 | ja | `GOTO[Collided 73,4] BITNOTEQ[Shot 30,1] GOTO[Shot 73,4]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 73 | 3 | Collided | 1 | nej |

## Areal 75 —  BOLTED INSIDE 

- Skala: 8 · Objekter: 42 (entrance ×3 · cube ×27 · wall ×4 · pyramid ×8) · Med FCL: 5
- Lokale entrances: id 1, id 255, id 4

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 67 | 6 | nej | `GOTO[Collided 67,6] BITNOTEQ[Shot 30,1] GOTO[Shot 67,6]` |
| 2 | Shot | 67 | 6 | ja | `GOTO[Collided 67,6] BITNOTEQ[Shot 30,1] GOTO[Shot 67,6]` |
| 5 | Collided | 82 | 230 | nej | `GOTO[Collided 82,230] BITNOTEQ[Shot 30,1] GOTO[Shot 82,230]` |
| 5 | Shot | 82 | 230 | ja | `GOTO[Collided 82,230] BITNOTEQ[Shot 30,1] GOTO[Shot 82,230]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 67 | 5 | Collided | 1 | nej |
| 67 | 5 | Shot | 1 | ja |
| 82 | 3 | Collided | 4 | nej |
| 82 | 3 | Shot | 4 | ja |

## Areal 76 —  YOU DID IT !  

- Skala: 16 · Objekter: 18 (entrance ×5 · cube ×2 · sensor ×1 · wall ×6 · polygon ×4) · Med FCL: 4
- Sensorer (type 2): obj 127
- Lokale entrances: id 1, id 255, id 2, id 3, id 4

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 5 | Collided | 68 | 7 | nej | `GOTO[Collided 68,7] BITNOTEQ[Shot 30,1] GOTO[Shot 68,7]` |
| 5 | Shot | 68 | 7 | ja | `GOTO[Collided 68,7] BITNOTEQ[Shot 30,1] GOTO[Shot 68,7]` |
| 6 | Collided | 68 | 8 | nej | `GOTO[Collided 68,8] BITNOTEQ[Shot 30,1] GOTO[Shot 68,8]` |
| 6 | Shot | 68 | 8 | ja | `GOTO[Collided 68,8] BITNOTEQ[Shot 30,1] GOTO[Shot 68,8]` |
| 7 | Collided | 19 | 13 | nej | `GOTO[Collided 19,13] BITNOTEQ[Shot 30,1] GOTO[Shot 19,13] STARTANIM[Collided 4,0] STARTANIM[Shot 4,0] CLEARBIT[Collided 20,0]` |
| 7 | Shot | 19 | 13 | ja | `GOTO[Collided 19,13] BITNOTEQ[Shot 30,1] GOTO[Shot 19,13] STARTANIM[Collided 4,0] STARTANIM[Shot 4,0] CLEARBIT[Collided 20,0]` |
| 8 | Collided | 43 | 1 | nej | `GOTO[Collided 43,1] BITNOTEQ[Shot 30,1] GOTO[Shot 43,1]` |
| 8 | Shot | 43 | 1 | ja | `GOTO[Collided 43,1] BITNOTEQ[Shot 30,1] GOTO[Shot 43,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 1 | 60 | Shot | 1 | nej |
| 19 | 12 | Collided | 3 | nej |
| 19 | 12 | Shot | 3 | ja |
| 43 | 2 | Collided | 4 | nej |
| 43 | 2 | Shot | 4 | ja |
| 68 | 9 | Collided | 1 | nej |
| 68 | 9 | Shot | 1 | ja |
| 68 | 10 | Collided | 2 | nej |
| 68 | 10 | Shot | 2 | ja |

## Areal 77 —  EAST PASSAGE  

- Skala: 16 · Objekter: 35 (entrance ×3 · cube ×2 · sensor ×1 · wall ×3 · polygon ×3 · polygon ×5 · polygon ×12 · polygon ×5 · polygon ×1) · Med FCL: 12
- Sensorer (type 2): obj 126
- Lokale entrances: id 1, id 255, id 2

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 3 | Collided | 42 | 41 | nej | `GOTO[Collided 42,41] BITNOTEQ[Shot 30,1] GOTO[Shot 42,41]` |
| 3 | Shot | 42 | 41 | ja | `GOTO[Collided 42,41] BITNOTEQ[Shot 30,1] GOTO[Shot 42,41]` |
| 4 | Collided | 37 | 8 | nej | `GOTO[Collided 37,8] BITNOTEQ[Shot 30,1] GOTO[Shot 37,8]` |
| 4 | Shot | 37 | 8 | ja | `GOTO[Collided 37,8] BITNOTEQ[Shot 30,1] GOTO[Shot 37,8]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 37 | 7 | Collided | 2 | nej |
| 37 | 7 | Shot | 2 | ja |
| 42 | 40 | Collided | 1 | nej |
| 42 | 40 | Shot | 1 | ja |

## Areal 78 —      OUCH!     

- Skala: 16 · Objekter: 9 (entrance ×3 · sensor ×3 · wall ×2 · group ×1) · Med FCL: 2
- Sensorer (type 2): obj 127, obj 126, obj 125
- Grupper (type 15): obj 10 (3 børn)
- Lokale entrances: id 255, id 2, id 1

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 3 | Collided | 43 | 48 | nej | `GOTO[Collided 43,48] BITNOTEQ[Shot 30,1] GOTO[Shot 43,48]` |
| 3 | Shot | 43 | 48 | ja | `GOTO[Collided 43,48] BITNOTEQ[Shot 30,1] GOTO[Shot 43,48]` |
| 4 | Collided | 19 | 1 | nej | `GOTO[Collided 19,1] BITNOTEQ[Shot 30,1] GOTO[Shot 19,1] STARTANIM[Collided 4,0] STARTANIM[Shot 4,0] CLEARBIT[Collided 20,0]` |
| 4 | Shot | 19 | 1 | ja | `GOTO[Collided 19,1] BITNOTEQ[Shot 30,1] GOTO[Shot 19,1] STARTANIM[Collided 4,0] STARTANIM[Shot 4,0] CLEARBIT[Collided 20,0]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 19 | 2 | Collided | 2 | nej |
| 19 | 2 | Shot | 2 | ja |
| 43 | 46 | Collided | 1 | nej |
| 43 | 46 | Shot | 1 | ja |

## Areal 80 —    YURRGGHH!   

- Skala: 9 · Objekter: 15 (entrance ×2 · cube ×6 · wall ×7) · Med FCL: 10
- Lokale entrances: id 255, id 1

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 81 | 229 | nej | `GOTO[Collided 81,229] BITNOTEQ[Shot 30,1] GOTO[Shot 81,229]` |
| 2 | Shot | 81 | 229 | ja | `GOTO[Collided 81,229] BITNOTEQ[Shot 30,1] GOTO[Shot 81,229]` |
| 3 | Collided | 27 | 3 | nej | `GOTO[Collided 27,3] BITNOTEQ[Shot 30,1] GOTO[Shot 27,3]` |
| 3 | Shot | 27 | 3 | ja | `GOTO[Collided 27,3] BITNOTEQ[Shot 30,1] GOTO[Shot 27,3]` |
| 7 | Collided | 103 | 20 | nej | `GOTO[Collided 103,20] BITNOTEQ[Shot 30,1] GOTO[Shot 103,20]` |
| 7 | Shot | 103 | 20 | ja | `GOTO[Collided 103,20] BITNOTEQ[Shot 30,1] GOTO[Shot 103,20]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 27 | 4 | Collided | 227 | nej |
| 27 | 4 | Shot | 227 | ja |
| 81 | 2 | Collided | 228 | nej |
| 81 | 2 | Shot | 228 | ja |
| 103 | 10 | Collided | 1 | nej |
| 103 | 10 | Shot | 1 | ja |

## Areal 81 —    YURRGGHH!   

- Skala: 9 · Objekter: 16 (entrance ×3 · cube ×3 · wall ×10) · Med FCL: 12
- Lokale entrances: id 1, id 255, id 10

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 80 | 228 | nej | `GOTO[Collided 80,228] BITNOTEQ[Shot 30,1] GOTO[Shot 80,228]` |
| 2 | Shot | 80 | 228 | ja | `GOTO[Collided 80,228] BITNOTEQ[Shot 30,1] GOTO[Shot 80,228]` |
| 3 | Collided | 82 | 229 | nej | `GOTO[Collided 82,229] BITNOTEQ[Shot 30,1] GOTO[Shot 82,229]` |
| 3 | Shot | 82 | 229 | ja | `GOTO[Collided 82,229] BITNOTEQ[Shot 30,1] GOTO[Shot 82,229]` |
| 4 | Collided | 14 | 32 | nej | `GOTO[Collided 14,32] BITNOTEQ[Shot 30,1] GOTO[Shot 14,32]` |
| 4 | Shot | 14 | 32 | ja | `GOTO[Collided 14,32] BITNOTEQ[Shot 30,1] GOTO[Shot 14,32]` |
| 9 | Collided | 103 | 16 | nej | `GOTO[Collided 103,16] BITNOTEQ[Shot 30,1] GOTO[Shot 103,16]` |
| 9 | Shot | 103 | 16 | ja | `GOTO[Collided 103,16] BITNOTEQ[Shot 30,1] GOTO[Shot 103,16]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 14 | 31 | Collided | 227 | nej |
| 14 | 31 | Shot | 227 | ja |
| 80 | 2 | Collided | 229 | nej |
| 80 | 2 | Shot | 229 | ja |
| 82 | 2 | Collided | 228 | nej |
| 82 | 2 | Shot | 228 | ja |
| 103 | 12 | Collided | 10 | nej |
| 103 | 12 | Shot | 10 | ja |

## Areal 82 —    YURRGGHH!   

- Skala: 9 · Objekter: 17 (entrance ×2 · cube ×1 · wall ×12 · polygon ×2) · Med FCL: 16
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 81 | 228 | nej | `GOTO[Collided 81,228] BITNOTEQ[Shot 30,1] GOTO[Shot 81,228]` |
| 2 | Shot | 81 | 228 | ja | `GOTO[Collided 81,228] BITNOTEQ[Shot 30,1] GOTO[Shot 81,228]` |
| 3 | Collided | 75 | 4 | nej | `GOTO[Collided 75,4] BITNOTEQ[Shot 30,1] GOTO[Shot 75,4]` |
| 3 | Shot | 75 | 4 | ja | `GOTO[Collided 75,4] BITNOTEQ[Shot 30,1] GOTO[Shot 75,4]` |
| 4 | Collided | 62 | 5 | nej | `GOTO[Collided 62,5] BITNOTEQ[Shot 30,1] GOTO[Shot 62,5]` |
| 4 | Shot | 62 | 5 | ja | `GOTO[Collided 62,5] BITNOTEQ[Shot 30,1] GOTO[Shot 62,5]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 62 | 6 | Collided | 227 | nej |
| 62 | 6 | Shot | 227 | ja |
| 75 | 5 | Collided | 230 | nej |
| 75 | 5 | Shot | 230 | ja |
| 81 | 3 | Collided | 229 | nej |
| 81 | 3 | Shot | 229 | ja |

## Areal 83 —     GRANARY    

- Skala: 4 · Objekter: 34 (entrance ×4 · cube ×22 · wall ×5 · pyramid ×1 · pyramid ×2) · Med FCL: 4
- Lokale entrances: id 1, id 255, id 28, id 32

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 2 | 47 | nej | `GOTO[Collided 2,47] BITNOTEQ[Shot 30,1] GOTO[Shot 2,47]` |
| 2 | Shot | 2 | 47 | ja | `GOTO[Collided 2,47] BITNOTEQ[Shot 30,1] GOTO[Shot 2,47]` |
| 14 | Collided | 95 | 139 | nej | `GOTO[Collided 95,139]` |
| 30 | Collided | 102 | 1 | nej | `GOTO[Collided 102,1] BITNOTEQ[Shot 30,1] GOTO[Shot 102,1]` |
| 30 | Shot | 102 | 1 | ja | `GOTO[Collided 102,1] BITNOTEQ[Shot 30,1] GOTO[Shot 102,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 2 | 33 | Collided | 1 | nej |
| 2 | 33 | Shot | 1 | ja |
| 2 | 57 | Collided | 28 | nej |
| 102 | 2 | Collided | 32 | nej |
| 102 | 2 | Shot | 32 | ja |

## Areal 84 —    STRENGTH    

- Skala: 8 · Objekter: 5 (entrance ×2 · sensor ×1 · polygon ×1 · polygon ×1) · Med FCL: 3
- Sensorer (type 2): obj 126
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 3 | Collided | 85 | 136 | nej | `GOTO[Collided 85,136] BITNOTEQ[Shot 30,1] GOTO[Shot 85,136]` |
| 3 | Shot | 85 | 136 | ja | `GOTO[Collided 85,136] BITNOTEQ[Shot 30,1] GOTO[Shot 85,136]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 4 | 20 | Collided | 139 | nej |
| 85 | 11 | Collided | 242 | nej |
| 85 | 11 | Shot | 242 | ja |

## Areal 85 —  N.EAST TOWER  

- Skala: 4 · Objekter: 10 (entrance ×4 · cube ×1 · wall ×3 · polygon ×1 · polygon ×1) · Med FCL: 6
- Lokale entrances: id 1, id 255, id 5, id 7

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 3 | Collided | 104 | 229 | nej | `GOTO[Collided 104,229] BITNOTEQ[Shot 30,1] GOTO[Shot 104,229]` |
| 3 | Shot | 104 | 229 | ja | `GOTO[Collided 104,229] BITNOTEQ[Shot 30,1] GOTO[Shot 104,229]` |
| 4 | Collided | 86 | 135 | nej | `GOTO[Collided 86,135] BITNOTEQ[Shot 30,1] GOTO[Shot 86,135]` |
| 4 | Shot | 86 | 135 | ja | `GOTO[Collided 86,135] BITNOTEQ[Shot 30,1] GOTO[Shot 86,135]` |
| 6 | Collided | 92 | 136 | nej | `GOTO[Collided 92,136] BITNOTEQ[Shot 30,1] GOTO[Shot 92,136]` |
| 6 | Shot | 92 | 136 | ja | `GOTO[Collided 92,136] BITNOTEQ[Shot 30,1] GOTO[Shot 92,136]` |
| 11 | Collided | 84 | 242 | nej | `GOTO[Collided 84,242] BITNOTEQ[Shot 30,1] GOTO[Shot 84,242]` |
| 11 | Shot | 84 | 242 | ja | `GOTO[Collided 84,242] BITNOTEQ[Shot 30,1] GOTO[Shot 84,242]` |
| 2 | Collided | 98 | 1 | nej | `GOTO[Collided 98,1] BITNOTEQ[Shot 30,1] GOTO[Shot 98,1]` |
| 2 | Shot | 98 | 1 | ja | `GOTO[Collided 98,1] BITNOTEQ[Shot 30,1] GOTO[Shot 98,1]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 84 | 3 | Collided | 136 | nej |
| 84 | 3 | Shot | 136 | ja |
| 86 | 2 | Collided | 5 | nej |
| 86 | 2 | Shot | 5 | ja |
| 92 | 3 | Collided | 7 | nej |
| 92 | 3 | Shot | 7 | ja |
| 98 | 3 | Collided | 135 | nej |
| 98 | 3 | Shot | 135 | ja |
| 104 | 3 | Collided | 134 | nej |
| 104 | 3 | Shot | 134 | ja |

## Areal 86 —  N.EAST TOWER  

- Skala: 4 · Objekter: 5 (entrance ×2 · wall ×3) · Med FCL: 4
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 85 | 5 | nej | `GOTO[Collided 85,5] BITNOTEQ[Shot 30,1] GOTO[Shot 85,5]` |
| 2 | Shot | 85 | 5 | ja | `GOTO[Collided 85,5] BITNOTEQ[Shot 30,1] GOTO[Shot 85,5]` |
| 3 | Collided | 87 | 1 | nej | `GOTO[Collided 87,1] BITNOTEQ[Shot 30,1] GOTO[Shot 87,1]` |
| 3 | Shot | 87 | 1 | ja | `GOTO[Collided 87,1] BITNOTEQ[Shot 30,1] GOTO[Shot 87,1]` |
| 4 | Collided | 91 | 135 | nej | `GOTO[Collided 91,135] BITNOTEQ[Shot 30,1] GOTO[Shot 91,135]` |
| 4 | Shot | 91 | 135 | ja | `GOTO[Collided 91,135] BITNOTEQ[Shot 30,1] GOTO[Shot 91,135]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 85 | 4 | Collided | 135 | nej |
| 85 | 4 | Shot | 135 | ja |
| 87 | 2 | Collided | 134 | nej |
| 87 | 2 | Shot | 134 | ja |
| 91 | 3 | Collided | 136 | nej |
| 91 | 3 | Shot | 136 | ja |

## Areal 87 —  N.EAST TOWER  

- Skala: 4 · Objekter: 7 (entrance ×3 · wall ×2 · polygon ×1 · polygon ×1) · Med FCL: 5
- Lokale entrances: id 255, id 1, id 4

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 86 | 134 | nej | `GOTO[Collided 86,134] BITNOTEQ[Shot 30,1] GOTO[Shot 86,134]` |
| 2 | Shot | 86 | 134 | ja | `GOTO[Collided 86,134] BITNOTEQ[Shot 30,1] GOTO[Shot 86,134]` |
| 3 | Collided | 88 | 136 | nej | `GOTO[Collided 88,136] BITNOTEQ[Shot 30,1] GOTO[Shot 88,136]` |
| 3 | Shot | 88 | 136 | ja | `GOTO[Collided 88,136] BITNOTEQ[Shot 30,1] GOTO[Shot 88,136]` |
| 7 | Collided | 94 | 242 | nej | `GOTO[Collided 94,242] BITNOTEQ[Shot 30,1] GOTO[Shot 94,242]` |
| 7 | Shot | 94 | 242 | ja | `GOTO[Collided 94,242] BITNOTEQ[Shot 30,1] GOTO[Shot 94,242]` |
| 5 | Collided | 98 | 4 | nej | `GOTO[Collided 98,4] BITNOTEQ[Shot 30,1] GOTO[Shot 98,4]` |
| 5 | Shot | 98 | 4 | ja | `GOTO[Collided 98,4] BITNOTEQ[Shot 30,1] GOTO[Shot 98,4]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 86 | 3 | Collided | 1 | nej |
| 86 | 3 | Shot | 1 | ja |
| 88 | 2 | Collided | 4 | nej |
| 88 | 2 | Shot | 4 | ja |
| 94 | 4 | Collided | 135 | nej |
| 94 | 4 | Shot | 135 | ja |
| 98 | 23 | Collided | 134 | nej |
| 98 | 23 | Shot | 134 | ja |

## Areal 88 —  N.EAST TOWER  

- Skala: 4 · Objekter: 6 (entrance ×3 · wall ×2 · polygon ×1) · Med FCL: 4
- Lokale entrances: id 1, id 255, id 4

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 87 | 4 | nej | `GOTO[Collided 87,4] BITNOTEQ[Shot 30,1] GOTO[Shot 87,4]` |
| 2 | Shot | 87 | 4 | ja | `GOTO[Collided 87,4] BITNOTEQ[Shot 30,1] GOTO[Shot 87,4]` |
| 3 | Collided | 89 | 135 | nej | `GOTO[Collided 89,135] BITNOTEQ[Shot 30,1] GOTO[Shot 89,135]` |
| 3 | Shot | 89 | 135 | ja | `GOTO[Collided 89,135] BITNOTEQ[Shot 30,1] GOTO[Shot 89,135]` |
| 6 | Collided | 95 | 242 | nej | `GOTO[Collided 95,242] BITNOTEQ[Shot 30,1] GOTO[Shot 95,242]` |
| 6 | Shot | 95 | 242 | ja | `GOTO[Collided 95,242] BITNOTEQ[Shot 30,1] GOTO[Shot 95,242]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 87 | 3 | Collided | 136 | nej |
| 87 | 3 | Shot | 136 | ja |
| 89 | 2 | Collided | 4 | nej |
| 89 | 2 | Shot | 4 | ja |
| 95 | 8 | Collided | 134 | nej |
| 95 | 8 | Shot | 134 | ja |

## Areal 89 —  N.EAST TOWER  

- Skala: 4 · Objekter: 9 (entrance ×3 · cube ×2 · wall ×4) · Med FCL: 6
- Lokale entrances: id 1, id 255, id 5

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 88 | 4 | nej | `GOTO[Collided 88,4] BITNOTEQ[Shot 30,1] GOTO[Shot 88,4]` |
| 2 | Shot | 88 | 4 | ja | `GOTO[Collided 88,4] BITNOTEQ[Shot 30,1] GOTO[Shot 88,4]` |
| 3 | Collided | 90 | 136 | nej | `GOTO[Collided 90,136] BITNOTEQ[Shot 30,1] GOTO[Shot 90,136]` |
| 3 | Shot | 90 | 136 | ja | `GOTO[Collided 90,136] BITNOTEQ[Shot 30,1] GOTO[Shot 90,136]` |
| 4 | Collided | 91 | 134 | nej | `GOTO[Collided 91,134] BITNOTEQ[Shot 30,1] GOTO[Shot 91,134]` |
| 4 | Shot | 91 | 134 | ja | `GOTO[Collided 91,134] BITNOTEQ[Shot 30,1] GOTO[Shot 91,134]` |
| 6 | Collided | 97 | 1 | nej | `GOTO[Collided 97,1] PRINT[Collided 16,0]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 88 | 3 | Collided | 135 | nej |
| 88 | 3 | Shot | 135 | ja |
| 90 | 3 | Collided | 134 | nej |
| 90 | 3 | Shot | 134 | ja |
| 91 | 2 | Collided | 5 | nej |
| 91 | 2 | Shot | 5 | ja |

## Areal 90 —  N.EAST TOWER  

- Skala: 4 · Objekter: 5 (entrance ×3 · wall ×1 · polygon ×1) · Med FCL: 3
- Lokale entrances: id 1, id 255, id 5

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 3 | Collided | 89 | 134 | nej | `GOTO[Collided 89,134] BITNOTEQ[Shot 30,1] GOTO[Shot 89,134]` |
| 3 | Shot | 89 | 134 | ja | `GOTO[Collided 89,134] BITNOTEQ[Shot 30,1] GOTO[Shot 89,134]` |
| 4 | Collided | 96 | 242 | nej | `GOTO[Collided 96,242] BITNOTEQ[Shot 30,1] GOTO[Shot 96,242]` |
| 4 | Shot | 96 | 242 | ja | `GOTO[Collided 96,242] BITNOTEQ[Shot 30,1] GOTO[Shot 96,242]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 89 | 3 | Collided | 136 | nej |
| 89 | 3 | Shot | 136 | ja |
| 96 | 7 | Collided | 5 | nej |
| 96 | 7 | Shot | 5 | ja |

## Areal 91 —  N.EAST TOWER  

- Skala: 4 · Objekter: 8 (entrance ×3 · wall ×3 · pyramid ×1 · polygon ×1) · Med FCL: 6
- Lokale entrances: id 1, id 255, id 6

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 89 | 5 | nej | `GOTO[Collided 89,5] BITNOTEQ[Shot 30,1] GOTO[Shot 89,5]` |
| 2 | Shot | 89 | 5 | ja | `GOTO[Collided 89,5] BITNOTEQ[Shot 30,1] GOTO[Shot 89,5]` |
| 3 | Collided | 86 | 136 | nej | `GOTO[Collided 86,136] BITNOTEQ[Shot 30,1] GOTO[Shot 86,136]` |
| 3 | Shot | 86 | 136 | ja | `GOTO[Collided 86,136] BITNOTEQ[Shot 30,1] GOTO[Shot 86,136]` |
| 4 | Collided | 92 | 135 | nej | `GOTO[Collided 92,135] BITNOTEQ[Shot 30,1] GOTO[Shot 92,135]` |
| 4 | Shot | 92 | 135 | ja | `GOTO[Collided 92,135] BITNOTEQ[Shot 30,1] GOTO[Shot 92,135]` |
| 7 | Collided | 93 | 242 | nej | `GOTO[Collided 93,242] BITNOTEQ[Shot 30,1] GOTO[Shot 93,242]` |
| 7 | Shot | 93 | 242 | ja | `GOTO[Collided 93,242] BITNOTEQ[Shot 30,1] GOTO[Shot 93,242]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 86 | 4 | Collided | 135 | nej |
| 86 | 4 | Shot | 135 | ja |
| 89 | 4 | Collided | 134 | nej |
| 89 | 4 | Shot | 134 | ja |
| 92 | 4 | Collided | 136 | nej |
| 92 | 4 | Shot | 136 | ja |
| 93 | 12 | Collided | 6 | nej |
| 93 | 12 | Shot | 6 | ja |

## Areal 92 —  N.EAST TOWER  

- Skala: 4 · Objekter: 4 (entrance ×2 · wall ×2) · Med FCL: 3
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 3 | Collided | 85 | 7 | nej | `GOTO[Collided 85,7] BITNOTEQ[Shot 30,1] GOTO[Shot 85,7]` |
| 3 | Shot | 85 | 7 | ja | `GOTO[Collided 85,7] BITNOTEQ[Shot 30,1] GOTO[Shot 85,7]` |
| 4 | Collided | 91 | 136 | nej | `GOTO[Collided 91,136] BITNOTEQ[Shot 30,1] GOTO[Shot 91,136]` |
| 4 | Shot | 91 | 136 | ja | `GOTO[Collided 91,136] BITNOTEQ[Shot 30,1] GOTO[Shot 91,136]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 85 | 6 | Collided | 136 | nej |
| 85 | 6 | Shot | 136 | ja |
| 91 | 4 | Collided | 135 | nej |
| 91 | 4 | Shot | 135 | ja |

## Areal 93 —    STRENGTH    

- Skala: 8 · Objekter: 13 (entrance ×2 · sensor ×1 · wall ×1 · pyramid ×1 · polygon ×2 · polygon ×4 · polygon ×1 · polygon ×1) · Med FCL: 4
- Sensorer (type 2): obj 126
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 12 | Collided | 91 | 6 | nej | `GOTO[Collided 91,6] BITNOTEQ[Shot 30,1] GOTO[Shot 91,6]` |
| 12 | Shot | 91 | 6 | ja | `GOTO[Collided 91,6] BITNOTEQ[Shot 30,1] GOTO[Shot 91,6]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 2 | 11 | Collided | 139 | ja |
| 2 | 11 | Shot | 139 | ja |
| 91 | 7 | Collided | 242 | nej |
| 91 | 7 | Shot | 242 | ja |

## Areal 94 —    STRENGTH    

- Skala: 8 · Objekter: 15 (entrance ×2 · cube ×1 · sensor ×1 · wall ×1 · polygon ×2 · polygon ×4 · polygon ×1 · polygon ×3) · Med FCL: 6
- Sensorer (type 2): obj 126
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 4 | Collided | 87 | 135 | nej | `GOTO[Collided 87,135] BITNOTEQ[Shot 30,1] GOTO[Shot 87,135]` |
| 4 | Shot | 87 | 135 | ja | `GOTO[Collided 87,135] BITNOTEQ[Shot 30,1] GOTO[Shot 87,135]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 27 | 23 | Collided | 139 | nej |
| 87 | 7 | Collided | 242 | nej |
| 87 | 7 | Shot | 242 | ja |

## Areal 95 —    STRENGTH    

- Skala: 8 · Objekter: 9 (entrance ×2 · sensor ×1 · pyramid ×2 · pyramid ×2 · polygon ×1 · polygon ×1) · Med FCL: 7
- Sensorer (type 2): obj 126
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 8 | Collided | 88 | 134 | nej | `GOTO[Collided 88,134] BITNOTEQ[Shot 30,1] GOTO[Shot 88,134]` |
| 8 | Shot | 88 | 134 | ja | `GOTO[Collided 88,134] BITNOTEQ[Shot 30,1] GOTO[Shot 88,134]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 83 | 14 | Collided | 139 | nej |
| 88 | 6 | Collided | 242 | nej |
| 88 | 6 | Shot | 242 | ja |

## Areal 96 —    STRENGTH    

- Skala: 8 · Objekter: 8 (entrance ×2 · sensor ×1 · pyramid ×2 · pyramid ×1 · polygon ×1 · polygon ×1) · Med FCL: 6
- Sensorer (type 2): obj 126
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 7 | Collided | 90 | 5 | nej | `GOTO[Collided 90,5] BITNOTEQ[Shot 30,1] GOTO[Shot 90,5]` |
| 7 | Shot | 90 | 5 | ja | `GOTO[Collided 90,5] BITNOTEQ[Shot 30,1] GOTO[Shot 90,5]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 1 | 54 | Collided | 139 | nej |
| 90 | 4 | Collided | 242 | nej |
| 90 | 4 | Shot | 242 | ja |

## Areal 97 —    HOSPITAL    

- Skala: 28 · Objekter: 30 (entrance ×1 · cube ×11 · wall ×5 · pyramid ×1 · pyramid ×1 · pyramid ×2 · polygon ×6 · polygon ×1 · polygon ×2) · Med FCL: 17
- Lokale entrances: id 1

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 8 | 21 | Collided | 1 | nej |
| 11 | 11 | Collided | 1 | nej |
| 11 | 11 | Shot | 1 | ja |
| 89 | 6 | Collided | 1 | nej |

## Areal 98 —  RIGHT ATRIUM  

- Skala: 4 · Objekter: 25 (entrance ×7 · cube ×5 · wall ×4 · polygon ×6 · polygon ×2 · polygon ×1) · Med FCL: 7
- Lokale entrances: id 255, id 1, id 4, id 19, id 20, id 21, id 22

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 5 | Collided | 100 | 1 | nej | `GOTO[Collided 100,1] BITNOTEQ[Shot 30,1] GOTO[Shot 100,1]` |
| 5 | Shot | 100 | 1 | ja | `GOTO[Collided 100,1] BITNOTEQ[Shot 30,1] GOTO[Shot 100,1]` |
| 6 | Collided | 99 | 1 | nej | `GOTO[Collided 99,1] BITNOTEQ[Shot 30,1] GOTO[Shot 99,1]` |
| 6 | Shot | 99 | 1 | ja | `GOTO[Collided 99,1] BITNOTEQ[Shot 30,1] GOTO[Shot 99,1]` |
| 7 | Collided | 101 | 1 | nej | `GOTO[Collided 101,1] BITNOTEQ[Shot 30,1] GOTO[Shot 101,1]` |
| 7 | Shot | 101 | 1 | ja | `GOTO[Collided 101,1] BITNOTEQ[Shot 30,1] GOTO[Shot 101,1]` |
| 23 | Collided | 87 | 134 | nej | `GOTO[Collided 87,134] BITNOTEQ[Shot 30,1] GOTO[Shot 87,134]` |
| 23 | Shot | 87 | 134 | ja | `GOTO[Collided 87,134] BITNOTEQ[Shot 30,1] GOTO[Shot 87,134]` |
| 3 | Collided | 85 | 135 | nej | `GOTO[Collided 85,135] BITNOTEQ[Shot 30,1] GOTO[Shot 85,135]` |
| 3 | Shot | 85 | 135 | ja | `GOTO[Collided 85,135] BITNOTEQ[Shot 30,1] GOTO[Shot 85,135]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 85 | 2 | Collided | 1 | nej |
| 85 | 2 | Shot | 1 | ja |
| 87 | 5 | Collided | 4 | nej |
| 87 | 5 | Shot | 4 | ja |
| 99 | 2 | Collided | 19 | nej |
| 99 | 2 | Shot | 19 | ja |
| 100 | 2 | Collided | 20 | nej |
| 100 | 2 | Shot | 20 | ja |
| 101 | 2 | Collided | 21 | nej |
| 101 | 2 | Shot | 21 | ja |

## Areal 99 —    HOT BATHS   

- Skala: 24 · Objekter: 54 (entrance ×4 · cube ×13 · sensor ×1 · wall ×9 · pyramid ×5 · pyramid ×6 · pyramid ×6 · polygon ×6 · polygon ×4) · Med FCL: 21
- Sensorer (type 2): obj 127
- Lokale entrances: id 255, id 1, id 17, id 18

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 98 | 19 | nej | `GOTO[Collided 98,19] BITNOTEQ[Shot 30,1] GOTO[Shot 98,19]` |
| 2 | Shot | 98 | 19 | ja | `GOTO[Collided 98,19] BITNOTEQ[Shot 30,1] GOTO[Shot 98,19]` |
| 3 | Collided | 99 | 18 | nej | `GOTO[Collided 99,18] LOOP[Collided 4,0] PRINT[Collided 16,0] ADDVAR[Collided 29,-1] REDRAW[Collided 0,0] DELAY[Collided 10,0] AGAIN[Collided 0,0] GOTO[Collided 99,17] LOOP[Collided 12,0] ADDVAR[Collided 29,-2] REDRAW[Collided 0,0] DELAY[Collided 10,0] AGAIN[Collided 0,0]` |
| 3 | Collided | 99 | 17 | nej | `GOTO[Collided 99,18] LOOP[Collided 4,0] PRINT[Collided 16,0] ADDVAR[Collided 29,-1] REDRAW[Collided 0,0] DELAY[Collided 10,0] AGAIN[Collided 0,0] GOTO[Collided 99,17] LOOP[Collided 12,0] ADDVAR[Collided 29,-2] REDRAW[Collided 0,0] DELAY[Collided 10,0] AGAIN[Collided 0,0]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 98 | 6 | Collided | 1 | nej |
| 98 | 6 | Shot | 1 | ja |
| 99 | 3 | Collided | 18 | nej |
| 99 | 3 | Collided | 17 | nej |

## Areal 100 — VAULT VESTIBULE

- Skala: 24 · Objekter: 43 (entrance ×2 · cube ×17 · sensor ×1 · wall ×3 · pyramid ×2 · pyramid ×6 · pyramid ×6 · polygon ×6) · Med FCL: 15
- Sensorer (type 2): obj 127
- Lokale entrances: id 1, id 255

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 98 | 20 | nej | `GOTO[Collided 98,20] BITNOTEQ[Shot 30,1] GOTO[Shot 98,20]` |
| 2 | Shot | 98 | 20 | ja | `GOTO[Collided 98,20] BITNOTEQ[Shot 30,1] GOTO[Shot 98,20]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 98 | 5 | Collided | 1 | nej |
| 98 | 5 | Shot | 1 | ja |

## Areal 101 — PENTACLE VAULT 

- Skala: 24 · Objekter: 46 (entrance ×2 · cube ×10 · sensor ×1 · wall ×17 · pyramid ×1 · pyramid ×5 · pyramid ×2 · polygon ×5 · polygon ×2 · group ×1) · Med FCL: 5
- Sensorer (type 2): obj 12
- Grupper (type 15): obj 28 (3 børn)
- Lokale entrances: id 255, id 1

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 98 | 21 | nej | `GOTO[Collided 98,21] BITNOTEQ[Shot 30,1] GOTO[Shot 98,21]` |
| 2 | Shot | 98 | 21 | ja | `GOTO[Collided 98,21] BITNOTEQ[Shot 30,1] GOTO[Shot 98,21]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 98 | 7 | Collided | 1 | nej |
| 98 | 7 | Shot | 1 | ja |

## Areal 102 —   LEFT LEDGE   

- Skala: 11 · Objekter: 20 (entrance ×2 · cube ×7 · wall ×1 · polygon ×4 · polygon ×4 · polygon ×1 · polygon ×1) · Med FCL: 4
- Lokale entrances: id 255, id 1

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 83 | 32 | nej | `GOTO[Collided 83,32] BITNOTEQ[Shot 30,1] GOTO[Shot 83,32]` |
| 2 | Shot | 83 | 32 | ja | `GOTO[Collided 83,32] BITNOTEQ[Shot 30,1] GOTO[Shot 83,32]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 83 | 30 | Collided | 1 | nej |
| 83 | 30 | Shot | 1 | ja |

## Areal 103 —   CURING ROOM  

- Skala: 4 · Objekter: 21 (entrance ×3 · cube ×12 · wall ×3 · polygon ×2 · polygon ×1) · Med FCL: 5
- Lokale entrances: id 16, id 1, id 20

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 10 | Collided | 80 | 1 | nej | `GOTO[Collided 80,1] BITNOTEQ[Shot 30,1] GOTO[Shot 80,1]` |
| 10 | Shot | 80 | 1 | ja | `GOTO[Collided 80,1] BITNOTEQ[Shot 30,1] GOTO[Shot 80,1]` |
| 11 | Collided | 8 | 2 | nej | `GOTO[Collided 8,2] BITNOTEQ[Shot 30,1] GOTO[Shot 8,2]` |
| 11 | Shot | 8 | 2 | ja | `GOTO[Collided 8,2] BITNOTEQ[Shot 30,1] GOTO[Shot 8,2]` |
| 12 | Collided | 81 | 10 | nej | `GOTO[Collided 81,10] BITNOTEQ[Shot 30,1] GOTO[Shot 81,10]` |
| 12 | Shot | 81 | 10 | ja | `GOTO[Collided 81,10] BITNOTEQ[Shot 30,1] GOTO[Shot 81,10]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 8 | 7 | Collided | 1 | nej |
| 8 | 7 | Shot | 1 | ja |
| 80 | 7 | Collided | 20 | nej |
| 80 | 7 | Shot | 20 | ja |
| 81 | 9 | Collided | 16 | nej |
| 81 | 9 | Shot | 16 | ja |

## Areal 104 —  WIZARD'S HUT  

- Skala: 9 · Objekter: 4 (entrance ×2 · wall ×2) · Med FCL: 3
- Lokale entrances: id 255, id 1

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 2 | Collided | 31 | 229 | nej | `GOTO[Collided 31,229] BITNOTEQ[Shot 30,1] GOTO[Shot 31,229]` |
| 2 | Shot | 31 | 229 | ja | `GOTO[Collided 31,229] BITNOTEQ[Shot 30,1] GOTO[Shot 31,229]` |
| 3 | Collided | 85 | 134 | nej | `GOTO[Collided 85,134] BITNOTEQ[Shot 30,1] GOTO[Shot 85,134]` |
| 3 | Shot | 85 | 134 | ja | `GOTO[Collided 85,134] BITNOTEQ[Shot 30,1] GOTO[Shot 85,134]` |

### Indgående exits (hvem kommer hertil)
| Fra areal | Obj | Betingelse | Entrance | Guard |
|---|---|---|---|---|
| 31 | 3 | Collided | 1 | nej |
| 31 | 3 | Shot | 1 | ja |
| 85 | 3 | Collided | 229 | nej |
| 85 | 3 | Shot | 229 | ja |

## Areal 255 —     LIBRARY    

- Skala: 1 · Objekter: 127 (entrance ×11 · cube ×74 · wall ×9 · pyramid ×1 · pyramid ×5 · pyramid ×5 · pyramid ×2 · polygon ×7 · polygon ×6 · polygon ×2 · polygon ×1 · group ×4) · Med FCL: 20
- Grupper (type 15): obj 182 (3 børn), obj 191 (3 børn), obj 195 (3 børn), obj 212 (3 børn)
- Lokale entrances: id 227, id 228, id 229, id 230, id 242, id 134, id 135, id 136, id 137, id 138, id 139

### Udgående exits (GOTO)
| Obj | Betingelse | → Areal | Entrance | Guard | FCL-stream |
|---|---|---|---|---|---|
| 166 | Collided | 11 | 3 | nej | `GOTO[Collided 11,3]` |
