# Castle Master: blokader, delmål og ruter

*Lavet af `examples/route_solver.rs`. Ret ikke i hånden.*

Spillet kan vindes med begge helte, men ikke ad den korte kæde i planen. Efter de ti pentacles, 28:10, 28:3, nøgle 3 i 29 og døren 73:17 er udgangen 73:3 synlig, men man kan ikke nå den: Magisters trone (73:9) fylder hullet mellem to mure, der er 17 celler høje, og man klatrer højst 16.

Tronen forsvinder kun, når Magister dør. Hans script er `73:14 S: IFGTEQ(28,25) ADDVAR(10,1) IFLTEQ(10,42) … ELSE ADDVAR(28,1) DESTROY(7) DESTROY(8) DESTROY(9) …`: mindst 25 ånder skal være dræbt, og så skal han rammes 43 gange. Der er præcis 26 andre ånder i spillet, så højst én kan springes over. Det var den logik, der manglede.

Der er én anden vej: brug 1:59 under start tolv gange (`1:59 A: ADDVAR(16,1) VARNOTEQ(16,12) VIS(36) VIS(37) VIS(55) VIS(56)`). Et skud på 1:55 giver alle nøgler, et skud på 1:37 fører til 65, og 1:56 giver alle ti pentacles. En spiller kan nå dem fra start. Så falder pentacles, vault og de fleste låse væk, men ikke ånderne og Magister.

Den ene af de ti pentacles (bit 14) ligger forskellige steder: prinsen skal have 94:5 i CAVERN, prinsessen 17:11 i KITCHEN. Det bestemmer scripts ved indgangen: `94: BITNOTEQ(32,0) VIS(5) … ELSE … INVIS(5)` og `17: BITNOTEQ(32,1) VIS(11) … ELSE … INVIS(11)`. Bit 32 er helten.

En af låsene er ikke tæt: terningen 53:18 dækker døren 53:7 til JUNK ROOM (61), men kanten af døren kan røres ved siden af terningen (`53:7 C: GOTO(61,1)`). Stenene 53:20 behøver derfor ikke at blive skudt væk. Døren 15:13 til GREAT HALL (6) er heller ikke tæt: inde i hjørnet mellem døren og muren kan fladen bag den (`15:6 C: GOTO(6,2)`) røres, uden at 15:14 bruges.


## Ruterne, som de er afspillet

| Rute | Vundet | Tid | Styrke mindst / til sidst | Ånder med Magister | Fil |
|---|---|---|---|---|---|
| Prinsen | ja | 6:13 | 10 / 14 | 27 | `crates/freescape-data/tests/route_prince.txt` |
| Prinsessen | ja | 6:08 | 10 / 12 | 27 | `crates/freescape-data/tests/route_princess.txt` |
| Skaberens genvej | ja | 4:29 | 10 / 13 | 27 | `crates/freescape-data/tests/route_hatch.txt` |
| Dørkanten | ja | 6:13 | 10 / 14 | 26 | `crates/freescape-data/tests/route_edge.txt` |

## Hvad der ikke kan undværes

Bevist af scripts alene (uden geometri, bortset fra de to forbehold under Metode): forbyd punktet, og areal 74 kan ikke nås. En handling står for alle objekter i arealet, der kører samme script: 45:38 er 45:35 til 45:38, 29:2 er også 29:16 til 29:18, og 28:11 er 28:11 til 28:14. Én af dem er nok.

### Prinsen, uden genvejen 1:59

- Arealer: COURTYARD (2), N.WEST TOWER (10), GATEHOUSE (20), DRAGON'S LAIR (21), VAULT VESTIBULE (28), PENTACLE VAULT (29), N.WEST TOWER (37), LIBRARY (44), SHRINE (45), S.EAST TOWER (49), N.WEST TOWER (53), DRAGON'S HOARD (58), DISPLAY CHAMBER (60), JUNK ROOM (61), S.EAST TOWER (65), MAGISTER (73), CAPTIVE (74), SPIRITS' ABODE (78), CHAPEL (83), CAVERN (84), CAVERN (93), CAVERN (95), CAVERN (96), CELLAR CORRIDOR (98), BELLTOWER (102)
- Bits (1–10 nøgler, 12–16 og 22–26 pentacles): 3, 4, 6, 12, 13, 14, 15, 16, 22, 23, 24, 25, 26
- Handlinger: COURTYARD 2:11 brug; N.WEST TOWER 10:24 brug; GATEHOUSE 20:30 brug; VAULT VESTIBULE 28:10 brug; PENTACLE VAULT 29:18 brug; N.WEST TOWER 37:13 brug; LIBRARY 44:25 brug; LIBRARY 44:41 gå; SHRINE 45:38 brug; S.EAST TOWER 49:8 gå; DRAGON'S HOARD 58:9 brug; DRAGON'S HOARD 58:29 brug; DISPLAY CHAMBER 60:32 brug; JUNK ROOM 61:22 brug; S.EAST TOWER 65:29 brug; MAGISTER 73:3 gå; MAGISTER 73:14 skyd; MAGISTER 73:17 brug; CAVERN 84:11 brug; CAVERN 93:5 brug; CAVERN 95:3 brug; CAVERN 96:3 brug; BELLTOWER 102:12 brug; BELLTOWER 102:16 brug
- Ånder: 26 findes ud over Magister. Uden én af dem kan spillet vindes i 26 af 26 tilfælde; uden to i 0.

### Prinsen, med genvejen 1:59

- Arealer: COURTYARD (2), N.WEST TOWER (37), S.EAST TOWER (65), MAGISTER (73), CAPTIVE (74), SPIRITS' ABODE (78), CELLAR CORRIDOR (98)
- Bits (1–10 nøgler, 12–16 og 22–26 pentacles): 3, 6
- Handlinger: S.EAST TOWER 65:29 brug; MAGISTER 73:3 gå; MAGISTER 73:14 skyd; MAGISTER 73:17 brug
- Ånder: 26 findes ud over Magister. Uden én af dem kan spillet vindes i 26 af 26 tilfælde; uden to i 0.

### Prinsessen, uden genvejen 1:59

- Arealer: COURTYARD (2), N.WEST TOWER (10), GATEHOUSE (20), DRAGON'S LAIR (21), VAULT VESTIBULE (28), PENTACLE VAULT (29), N.WEST TOWER (37), LIBRARY (44), SHRINE (45), S.EAST TOWER (49), N.WEST TOWER (53), DRAGON'S HOARD (58), DISPLAY CHAMBER (60), JUNK ROOM (61), S.EAST TOWER (65), MAGISTER (73), CAPTIVE (74), SPIRITS' ABODE (78), CHAPEL (83), CAVERN (84), CAVERN (93), CAVERN (95), CAVERN (96), CELLAR CORRIDOR (98), BELLTOWER (102)
- Bits (1–10 nøgler, 12–16 og 22–26 pentacles): 3, 4, 6, 12, 13, 14, 15, 16, 22, 23, 24, 25, 26
- Handlinger: N.WEST TOWER 10:24 brug; GATEHOUSE 20:30 brug; VAULT VESTIBULE 28:10 brug; VAULT VESTIBULE 28:11 brug; PENTACLE VAULT 29:2 brug; N.WEST TOWER 37:13 brug; LIBRARY 44:25 brug; LIBRARY 44:41 gå; SHRINE 45:38 brug; S.EAST TOWER 49:8 gå; DRAGON'S HOARD 58:9 brug; DRAGON'S HOARD 58:29 brug; DISPLAY CHAMBER 60:32 brug; JUNK ROOM 61:22 brug; S.EAST TOWER 65:29 brug; MAGISTER 73:3 gå; MAGISTER 73:14 skyd; MAGISTER 73:17 brug; CAVERN 84:11 brug; CAVERN 93:5 brug; CAVERN 95:3 brug; CAVERN 96:3 brug; BELLTOWER 102:12 brug; BELLTOWER 102:16 brug
- Ånder: 26 findes ud over Magister. Uden én af dem kan spillet vindes i 26 af 26 tilfælde; uden to i 0.

### Prinsessen, med genvejen 1:59

- Arealer: COURTYARD (2), N.WEST TOWER (37), S.EAST TOWER (65), MAGISTER (73), CAPTIVE (74), SPIRITS' ABODE (78), CELLAR CORRIDOR (98)
- Bits (1–10 nøgler, 12–16 og 22–26 pentacles): 3, 6
- Handlinger: S.EAST TOWER 65:29 brug; MAGISTER 73:3 gå; MAGISTER 73:14 skyd; MAGISTER 73:17 brug
- Ånder: 26 findes ud over Magister. Uden én af dem kan spillet vindes i 26 af 26 tilfælde; uden to i 0.

### Tvungne rækkefølger (prinsen, uden genvejen)

Den første skal ske før den anden; det følger af scripts.

- COURTYARD 2:11 brug før LIBRARY 44:25 brug
- N.WEST TOWER 10:24 brug før VAULT VESTIBULE 28:10 brug
- GATEHOUSE 20:30 brug før VAULT VESTIBULE 28:10 brug
- VAULT VESTIBULE 28:10 brug før PENTACLE VAULT 29:18 brug
- PENTACLE VAULT 29:18 brug før MAGISTER 73:3 gå
- N.WEST TOWER 37:13 brug før LIBRARY 44:25 brug
- LIBRARY 44:25 brug før LIBRARY 44:41 gå
- LIBRARY 44:41 gå før SHRINE 45:38 brug
- SHRINE 45:38 brug før MAGISTER 73:14 skyd
- SHRINE 45:38 brug før MAGISTER 73:17 brug
- S.EAST TOWER 49:8 gå før DRAGON'S HOARD 58:9 brug
- DRAGON'S HOARD 58:9 brug før DRAGON'S HOARD 58:29 brug
- DRAGON'S HOARD 58:29 brug før VAULT VESTIBULE 28:10 brug
- DISPLAY CHAMBER 60:32 brug før VAULT VESTIBULE 28:10 brug
- JUNK ROOM 61:22 brug før VAULT VESTIBULE 28:10 brug
- S.EAST TOWER 65:29 brug før MAGISTER 73:14 skyd
- S.EAST TOWER 65:29 brug før MAGISTER 73:17 brug
- MAGISTER 73:14 skyd før MAGISTER 73:3 gå
- MAGISTER 73:17 brug før MAGISTER 73:3 gå
- CAVERN 84:11 brug før VAULT VESTIBULE 28:10 brug
- CAVERN 93:5 brug før VAULT VESTIBULE 28:10 brug
- CAVERN 95:3 brug før VAULT VESTIBULE 28:10 brug
- CAVERN 96:3 brug før VAULT VESTIBULE 28:10 brug
- BELLTOWER 102:12 brug før BELLTOWER 102:16 brug
- BELLTOWER 102:16 brug før VAULT VESTIBULE 28:10 brug

## Delmål og andre måder: prinsen

Ruten er skåret ned: enhver handling, resten kan klare sig uden, er taget ud. For hver af de andre er det prøvet at forbyde den og søge efter en anden vej blandt alle kendte handlinger.

| Handling | Første ting, der ikke kan gøres uden | Kan den undværes? |
|---|---|---|
| WILDERNESS 1:28 skyd | COURTYARD 2:30 skyd | ja, med noget af: N.WEST TOWER 10:16 brug; N.WEST TOWER 10:17 brug; N.WEST TOWER 10:28 brug; S.EAST TOWER 13:13 brug; S.EAST TOWER 13:17 brug; S.EAST TOWER 13:20 brug; HAY BARN 3:34 brug; STABLES 5:21 brug; STABLES 5:24 brug; SMITHY 7:27 brug; N.EAST TOWER 8:27 brug; N.WEST TOWER 10:18 brug; N.WEST TOWER 10:25 brug; S.WEST TOWER 15:20 brug; STAIRWELL 24:23 brug; STAIRWELL 24:25 brug; N.WEST TOWER 37:16 brug; N.WEST TOWER 37:24 brug; S.EAST TOWER 49:16 brug; N.EAST TOWER 51:10 brug; N.EAST TOWER 51:11 brug; N.EAST TOWER 51:17 brug; N.WEST TOWER 53:20 skyd; DISPLAY CHAMBER 60:19 brug; INN 64:30 brug; INN 64:31 brug; S.EAST TOWER 65:32 brug; S.EAST TOWER 65:33 brug |
| COURTYARD 2:30 skyd | COURTYARD 2:49 skyd | ja, hvis den ånd springes over |
| COURTYARD 2:49 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| BELLTOWER 102:12 brug |  | nej (bevist af data) |
| BELLTOWER 102:16 brug |  | nej (bevist af data) |
| S.EAST TOWER 13:32 brug | KITCHEN 17:29 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke KITCHEN 17:29 brug; S.EAST TOWER 13:23 brug; IGOR'S CHAMBER 22:29 brug; IGOR'S CHAMBER 22:37 brug; IGOR'S CHAMBER 22:8 skyd; og 59 til) |
| KITCHEN 17:29 brug | S.EAST TOWER 13:23 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke S.EAST TOWER 13:23 brug; IGOR'S CHAMBER 22:29 brug; IGOR'S CHAMBER 22:37 brug; IGOR'S CHAMBER 22:8 skyd; STAIRCASE 81:14 brug; og 58 til) |
| S.EAST TOWER 13:23 brug | IGOR'S CHAMBER 22:29 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke IGOR'S CHAMBER 22:29 brug; IGOR'S CHAMBER 22:37 brug; IGOR'S CHAMBER 22:8 skyd; STAIRCASE 81:14 brug; STAIRCASE 80:11 brug; og 57 til) |
| IGOR'S CHAMBER 22:29 brug | IGOR'S CHAMBER 22:37 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke IGOR'S CHAMBER 22:37 brug; STAIRCASE 81:14 brug; STAIRCASE 80:11 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:14 brug; og 55 til) |
| IGOR'S CHAMBER 22:37 brug | STAIRCASE 81:14 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke STAIRCASE 81:14 brug; STAIRCASE 80:11 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:14 brug; N.WEST TOWER 76:170 skyd; og 54 til) |
| IGOR'S CHAMBER 22:8 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| S.WEST TOWER 15:14 brug | GREAT HALL 6:192 skyd | ja, med noget af: N.WEST TOWER 10:16 brug; N.WEST TOWER 10:17 brug; N.WEST TOWER 10:18 brug; N.WEST TOWER 10:25 brug; N.WEST TOWER 10:28 brug; S.EAST TOWER 13:13 brug; S.EAST TOWER 13:17 brug; S.EAST TOWER 13:20 brug; STAIRWELL 24:23 brug; N.WEST TOWER 37:16 brug; N.WEST TOWER 37:24 brug; HAY BARN 3:34 brug; S.EAST TOWER 49:16 brug; N.EAST TOWER 51:10 brug; N.EAST TOWER 51:11 brug; N.EAST TOWER 51:17 brug; N.WEST TOWER 53:20 skyd; STABLES 5:21 brug; STABLES 5:24 brug; DISPLAY CHAMBER 60:19 brug; INN 64:30 brug; INN 64:31 brug; S.EAST TOWER 65:33 brug; SMITHY 7:27 brug; N.EAST TOWER 8:27 brug; S.EAST TOWER 65:32 brug |
| GREAT HALL 6:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| HAY BARN 3:3 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| COURTYARD 2:11 brug |  | nej (bevist af data) |
| N.EAST TOWER 8:22 brug | HOT BATHS 27:170 skyd | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke SPIRITS' ABODE 78:192 skyd; VAULT VESTIBULE 28:10 brug; PENTACLE VAULT 29:18 brug) |
| HOT BATHS 27:170 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| HOT BATHS 27:20 brug | DUNGEON 101:27 skyd | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke CAVERN 94:5 brug; VAULT VESTIBULE 28:10 brug; PENTACLE VAULT 29:18 brug) |
| N.WEST TOWER 10:24 brug |  | nej (bevist af data) |
| VAULT VESTIBULE 28:11 brug | S.EAST TOWER 13:30 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke S.EAST TOWER 13:30 brug; S.EAST TOWER 33:11 brug; POTTERY 46:37 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:14 brug; og 36 til) |
| VAULT VESTIBULE 28:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| N.WEST TOWER 10:22 skyd | SPIRITS' ABODE 78:192 skyd | ja, hvis den ånd springes over |
| S.EAST TOWER 13:30 brug | S.EAST TOWER 33:11 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke S.EAST TOWER 33:11 brug; POTTERY 46:37 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:14 brug; N.WEST TOWER 76:170 skyd; og 35 til) |
| S.EAST TOWER 33:11 brug | POTTERY 46:37 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke POTTERY 46:37 brug; N.WEST TOWER 76:170 skyd; SPIRITS' ABODE 78:188 skyd; SPIRITS' ABODE 78:170 skyd; SPIRITS' ABODE 78:192 skyd; og 51 til) |
| POTTERY 46:37 brug | HOSPITAL 14:192 skyd | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke N.WEST TOWER 76:170 skyd; SPIRITS' ABODE 78:188 skyd; SPIRITS' ABODE 78:170 skyd; SPIRITS' ABODE 78:192 skyd; WIZARD'S HUT 4:7 brug; og 50 til) |
| HOSPITAL 14:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| STAIRCASE 81:14 brug | STAIRCASE 80:11 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke SPIRITS' ABODE 78:192 skyd; DUNGEON 101:27 skyd) |
| STORES 62:36 brug | STORES 62:192 skyd | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke STORES 62:192 skyd; SPIRITS' ABODE 78:192 skyd) |
| STORES 62:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| STAIRCASE 80:11 brug | SPIRITS' ABODE 78:192 skyd | ja, hvis den ånd springes over |
| N.EAST TOWER 67:10 brug | S.EAST TOWER 65:29 brug | ja, med noget af: KING'S SOLAR 18:6 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:12 brug; N.EAST TOWER 67:13 brug; N.EAST TOWER 67:14 brug |
| N.EAST TOWER 67:14 brug | S.EAST TOWER 65:29 brug | ja, med noget af: KING'S SOLAR 18:6 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:12 brug; N.EAST TOWER 67:13 brug |
| N.WEST TOWER 76:170 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| SPIRITS' ABODE 78:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| SPIRITS' ABODE 78:170 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| SPIRITS' ABODE 78:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| WIZARD'S HUT 4:7 brug | CAVERN 84:11 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke CAVERN 84:11 brug; VAULT VESTIBULE 28:10 brug; PENTACLE VAULT 29:18 brug) |
| WIZARD'S HUT 4:14 brug | S.EAST TOWER 65:13 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke S.EAST TOWER 65:13 brug; KING'S SOLAR 18:6 brug; KING'S SOLAR 18:188 skyd; S.EAST TOWER 65:24 brug; S.EAST TOWER 65:29 brug; og 18 til) |
| N.WEST TOWER 37:13 brug |  | nej (bevist af data) |
| LIBRARY 44:25 brug |  | nej (bevist af data) |
| LIBRARY 44:41 gå |  | nej (bevist af data) |
| ARMOURY 77:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| N.WEST TOWER 53:24 skyd | N.WEST TOWER 53:16 brug | ja, med noget af: N.WEST TOWER 10:16 brug; N.WEST TOWER 10:17 brug; N.WEST TOWER 10:18 brug; N.WEST TOWER 10:25 brug; N.WEST TOWER 10:28 brug; S.EAST TOWER 13:13 brug; S.EAST TOWER 13:17 brug; S.EAST TOWER 13:20 brug; S.WEST TOWER 15:20 brug; STAIRWELL 24:23 brug; N.WEST TOWER 37:16 brug; N.WEST TOWER 37:24 brug; HAY BARN 3:34 brug; LIBRARY 44:25 brug; S.EAST TOWER 49:16 brug; N.EAST TOWER 51:10 brug; N.EAST TOWER 51:11 brug; N.EAST TOWER 51:17 brug; N.WEST TOWER 53:20 skyd; STABLES 5:21 brug; STABLES 5:24 brug; INN 64:30 brug; INN 64:31 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:14 brug; SMITHY 7:27 brug; N.EAST TOWER 8:27 brug |
| N.WEST TOWER 53:16 brug | DISPLAY CHAMBER 60:32 brug | ja, med noget af: N.WEST TOWER 10:16 brug; N.WEST TOWER 10:17 brug; N.WEST TOWER 10:18 brug; N.WEST TOWER 10:25 brug; N.WEST TOWER 10:28 brug; S.EAST TOWER 13:13 brug; S.EAST TOWER 13:17 brug; S.EAST TOWER 13:20 brug; S.WEST TOWER 15:20 brug; STAIRWELL 24:23 brug; N.WEST TOWER 37:16 brug; N.WEST TOWER 37:24 brug; HAY BARN 3:34 brug; LIBRARY 44:25 brug; S.EAST TOWER 49:16 brug; N.EAST TOWER 51:10 brug; N.EAST TOWER 51:11 brug; N.EAST TOWER 51:17 brug; N.WEST TOWER 53:20 skyd; STABLES 5:21 brug; STABLES 5:24 brug; INN 64:30 brug; INN 64:31 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:14 brug; SMITHY 7:27 brug; N.EAST TOWER 8:27 brug |
| JUNK ROOM 61:22 brug |  | nej (bevist af data) |
| GATEHOUSE 20:30 brug |  | nej (bevist af data) |
| GRANARY 19:3 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| GRANARY 19:38 brug | GRANARY 19:48 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke GRANARY 19:48 brug; GRANARY 19:37 brug; GRANARY 19:45 brug; DISPLAY CHAMBER 60:32 brug; VAULT VESTIBULE 28:10 brug; PENTACLE VAULT 29:18 brug) |
| GRANARY 19:48 brug | GRANARY 19:37 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke GRANARY 19:37 brug; GRANARY 19:45 brug; DISPLAY CHAMBER 60:32 brug; VAULT VESTIBULE 28:10 brug; PENTACLE VAULT 29:18 brug) |
| GRANARY 19:37 brug | GRANARY 19:45 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke GRANARY 19:45 brug; DISPLAY CHAMBER 60:32 brug; VAULT VESTIBULE 28:10 brug; PENTACLE VAULT 29:18 brug) |
| GRANARY 19:45 brug | DISPLAY CHAMBER 60:32 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke DISPLAY CHAMBER 60:32 brug; VAULT VESTIBULE 28:10 brug; PENTACLE VAULT 29:18 brug) |
| GYMNASIUM 43:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| SHRINE 45:35 brug |  | nej (bevist af data) |
| DISPLAY CHAMBER 60:32 brug |  | nej (bevist af data) |
| DRAGON'S LAIR 21:10 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S LAIR 21:11 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S LAIR 21:12 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S LAIR 21:13 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S LAIR 21:17 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S LAIR 21:18 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S HOARD 58:28 brug | DRAGON'S HOARD 58:9 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke DRAGON'S HOARD 58:9 brug; DRAGON'S HOARD 58:29 brug; VAULT VESTIBULE 28:10 brug; PENTACLE VAULT 29:18 brug) |
| DRAGON'S HOARD 58:9 brug |  | nej (bevist af data) |
| DRAGON'S HOARD 58:29 brug |  | nej (bevist af data) |
| DRAGON'S LAIR 21:0 tid |  | ånd eller Magister: højst én af de 26 kan springes over |
| S.EAST TOWER 65:13 brug | KING'S SOLAR 18:6 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke KING'S SOLAR 18:6 brug; KING'S SOLAR 18:188 skyd; S.EAST TOWER 65:24 brug; S.EAST TOWER 65:29 brug) |
| KING'S SOLAR 18:6 brug | S.EAST TOWER 65:24 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke S.EAST TOWER 65:24 brug; S.EAST TOWER 65:29 brug) |
| KING'S SOLAR 18:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| N.EAST TOWER 67:13 brug | S.EAST TOWER 65:29 brug | ja, med noget af: KING'S SOLAR 18:6 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:12 brug; N.EAST TOWER 67:14 brug |
| N.EAST TOWER 67:12 brug | S.EAST TOWER 65:29 brug | ja, med noget af: KING'S SOLAR 18:6 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:13 brug; N.EAST TOWER 67:14 brug |
| S.EAST TOWER 65:24 brug | S.EAST TOWER 65:29 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke S.EAST TOWER 65:29 brug) |
| N.EAST TOWER 67:0 tid | S.EAST TOWER 65:29 brug | ja, med noget af: KING'S SOLAR 18:6 brug; S.EAST TOWER 65:33 brug |
| S.EAST TOWER 65:29 brug |  | nej (bevist af data) |
| CAVERN 93:5 brug |  | nej (bevist af data) |
| CELLAR STEPS 31:7 brug | CAVERN 84:11 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke CAVERN 84:11 brug; CAVERN 96:3 brug; CAVERN 95:3 brug; CAVERN 94:5 brug; CURING ROOM 42:192 skyd; og 2 til) |
| DUNGEON 101:0 tid | DUNGEON 101:27 skyd | ja, hvis den ånd springes over |
| DUNGEON 101:27 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| CAVERN 93:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| CAVERN 84:11 brug |  | nej (bevist af data) |
| CAVERN 84:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| CAVERN 96:3 brug |  | nej (bevist af data) |
| CAVERN 96:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| CAVERN 95:3 brug |  | nej (bevist af data) |
| CAVERN 95:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| CAVERN 94:5 brug | VAULT VESTIBULE 28:10 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke VAULT VESTIBULE 28:10 brug; PENTACLE VAULT 29:18 brug) |
| CAVERN 94:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| CURING ROOM 42:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| TORTURE CHAMBER 99:170 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| WINE CELLAR 100:170 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| VAULT VESTIBULE 28:10 brug |  | nej (bevist af data) |
| PENTACLE VAULT 29:18 brug |  | nej (bevist af data) |
| MAGISTER 73:17 brug |  | nej (bevist af data) |
| MAGISTER 73:14 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| MAGISTER 73:3 gå |  | nej (bevist af data) |

Taget ud, fordi resten klarer sig uden: CELLAR CORRIDOR 98:7 gå; EAST PASSAGE 66:5 gå; S.EAST TOWER 65:32 brug; S.EAST TOWER 49:16 brug; WILDERNESS 1:52 brug; INN 64:30 brug; INN 64:31 brug; N.EAST TOWER 51:17 brug; S.EAST TOWER 13:20 brug; N.WEST TOWER 37:16 brug; GRANARY 19:27 brug; N.EAST TOWER 51:10 brug; STAIRWELL 24:25 brug; STAIRWELL 24:23 brug; N.EAST TOWER 51:11 brug; N.WEST TOWER 53:18 brug; N.WEST TOWER 53:20 skyd; N.WEST TOWER 37:24 brug; NORTH PASSAGE 72:4 skyd; N.WEST TOWER 10:16 brug; N.WEST TOWER 10:18 brug; N.WEST TOWER 10:17 brug; STABLES 5:21 brug; HAY BARN 3:34 brug; COURTYARD 2:56 brug.

## Delmål og andre måder: prinsessen

Ruten er skåret ned: enhver handling, resten kan klare sig uden, er taget ud. For hver af de andre er det prøvet at forbyde den og søge efter en anden vej blandt alle kendte handlinger.

| Handling | Første ting, der ikke kan gøres uden | Kan den undværes? |
|---|---|---|
| WILDERNESS 1:28 skyd | COURTYARD 2:56 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke COURTYARD 2:56 brug; SPIRITS' ABODE 78:192 skyd; S.EAST TOWER 65:13 brug; KING'S SOLAR 18:6 brug; KING'S SOLAR 18:188 skyd; og 2 til) |
| COURTYARD 2:56 brug | S.EAST TOWER 65:13 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke S.EAST TOWER 65:13 brug; KING'S SOLAR 18:6 brug; KING'S SOLAR 18:188 skyd; S.EAST TOWER 65:24 brug; S.EAST TOWER 65:29 brug; og 18 til) |
| COURTYARD 2:30 skyd | COURTYARD 2:49 skyd | ja, hvis den ånd springes over |
| COURTYARD 2:49 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| BELLTOWER 102:12 brug |  | nej (bevist af data) |
| BELLTOWER 102:16 brug |  | nej (bevist af data) |
| S.EAST TOWER 13:32 brug | KITCHEN 17:29 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke KITCHEN 17:29 brug; S.EAST TOWER 13:23 brug; IGOR'S CHAMBER 22:29 brug; IGOR'S CHAMBER 22:37 brug; IGOR'S CHAMBER 22:8 skyd; og 58 til) |
| KITCHEN 17:29 brug | S.EAST TOWER 13:23 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke S.EAST TOWER 13:23 brug; IGOR'S CHAMBER 22:29 brug; IGOR'S CHAMBER 22:37 brug; IGOR'S CHAMBER 22:8 skyd; STAIRCASE 81:14 brug; og 57 til) |
| S.EAST TOWER 13:23 brug | IGOR'S CHAMBER 22:29 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke IGOR'S CHAMBER 22:29 brug; IGOR'S CHAMBER 22:37 brug; IGOR'S CHAMBER 22:8 skyd; STAIRCASE 81:14 brug; STAIRCASE 80:11 brug; og 56 til) |
| IGOR'S CHAMBER 22:29 brug | IGOR'S CHAMBER 22:37 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke IGOR'S CHAMBER 22:37 brug; STAIRCASE 81:14 brug; STAIRCASE 80:11 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:14 brug; og 54 til) |
| IGOR'S CHAMBER 22:37 brug | STAIRCASE 81:14 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke STAIRCASE 81:14 brug; STAIRCASE 80:11 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:14 brug; N.WEST TOWER 76:170 skyd; og 53 til) |
| IGOR'S CHAMBER 22:8 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| S.WEST TOWER 15:14 brug | GREAT HALL 6:192 skyd | ja, med noget af: N.WEST TOWER 10:16 brug; N.WEST TOWER 10:17 brug; N.WEST TOWER 10:18 brug; N.WEST TOWER 10:25 brug; N.WEST TOWER 10:28 brug; S.EAST TOWER 13:13 brug; S.EAST TOWER 13:17 brug; S.EAST TOWER 13:20 brug; STAIRWELL 24:23 brug; N.WEST TOWER 37:16 brug; N.WEST TOWER 37:24 brug; HAY BARN 3:34 brug; S.EAST TOWER 49:16 brug; WIZARD'S HUT 4:14 brug; N.EAST TOWER 51:10 brug; N.EAST TOWER 51:11 brug; N.EAST TOWER 51:17 brug; N.WEST TOWER 53:20 skyd; STABLES 5:21 brug; STABLES 5:24 brug; DISPLAY CHAMBER 60:19 brug; INN 64:30 brug; INN 64:31 brug; S.EAST TOWER 65:33 brug; SMITHY 7:27 brug; N.EAST TOWER 8:27 brug; GRANARY 19:27 brug; S.EAST TOWER 65:32 brug |
| GREAT HALL 6:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| HAY BARN 3:3 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| COURTYARD 2:11 brug | S.EAST TOWER 13:30 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke S.EAST TOWER 13:30 brug; S.EAST TOWER 33:11 brug; POTTERY 46:37 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:14 brug; og 35 til) |
| N.EAST TOWER 8:22 brug | HOT BATHS 27:170 skyd | ja, med noget af: N.WEST TOWER 10:16 brug; N.WEST TOWER 10:17 brug; N.WEST TOWER 10:18 brug; N.WEST TOWER 10:25 brug; N.WEST TOWER 10:28 brug; S.EAST TOWER 13:13 brug; S.EAST TOWER 13:17 brug; S.EAST TOWER 13:20 brug; S.WEST TOWER 15:20 brug; STAIRWELL 24:23 brug; N.WEST TOWER 37:16 brug; N.WEST TOWER 37:24 brug; HAY BARN 3:34 brug; S.EAST TOWER 49:16 brug; WIZARD'S HUT 4:14 brug; N.EAST TOWER 51:10 brug; N.EAST TOWER 51:11 brug; N.EAST TOWER 51:17 brug; N.WEST TOWER 53:20 skyd; STABLES 5:21 brug; STABLES 5:24 brug; DISPLAY CHAMBER 60:19 brug; INN 64:30 brug; INN 64:31 brug; S.EAST TOWER 65:33 brug; SMITHY 7:27 brug; N.EAST TOWER 8:27 brug; S.WEST TOWER 15:14 brug; GRANARY 19:27 brug; S.EAST TOWER 65:32 brug |
| HOT BATHS 27:170 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| HOT BATHS 27:20 brug | DUNGEON 101:27 skyd | ja, hvis den ånd springes over |
| N.WEST TOWER 10:24 brug |  | nej (bevist af data) |
| VAULT VESTIBULE 28:11 brug |  | nej (bevist af data) |
| VAULT VESTIBULE 28:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| N.WEST TOWER 10:22 skyd | SPIRITS' ABODE 78:192 skyd | ja, hvis den ånd springes over |
| S.EAST TOWER 13:30 brug | S.EAST TOWER 33:11 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke S.EAST TOWER 33:11 brug; POTTERY 46:37 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:14 brug; N.WEST TOWER 76:170 skyd; og 34 til) |
| S.EAST TOWER 33:11 brug | POTTERY 46:37 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke POTTERY 46:37 brug; WIZARD'S HUT 4:7 brug; DRAGON'S LAIR 21:10 skyd; DRAGON'S LAIR 21:11 skyd; DRAGON'S LAIR 21:12 skyd; og 12 til) |
| POTTERY 46:37 brug | HOSPITAL 14:192 skyd | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke WIZARD'S HUT 4:7 brug; DRAGON'S LAIR 21:10 skyd; DRAGON'S LAIR 21:11 skyd; DRAGON'S LAIR 21:12 skyd; DRAGON'S LAIR 21:13 skyd; og 11 til) |
| HOSPITAL 14:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| STAIRCASE 81:14 brug | STAIRCASE 80:11 brug | ja, med noget af: N.EAST TOWER 51:11 brug; N.EAST TOWER 51:17 brug; N.WEST TOWER 53:20 skyd; DISPLAY CHAMBER 60:19 brug; STAIRCASE 82:16 brug; N.EAST TOWER 8:27 brug; CELLAR CORRIDOR 98:7 gå; N.WEST TOWER 10:16 brug; N.WEST TOWER 10:17 brug; N.WEST TOWER 10:18 brug; N.WEST TOWER 10:25 brug; N.WEST TOWER 10:28 brug; S.EAST TOWER 13:13 brug; S.EAST TOWER 13:17 brug; S.EAST TOWER 13:20 brug; S.WEST TOWER 15:20 brug; STAIRWELL 24:23 brug; N.WEST TOWER 37:16 brug; N.WEST TOWER 37:24 brug; HAY BARN 3:34 brug; S.EAST TOWER 49:16 brug; WIZARD'S HUT 4:14 brug; N.EAST TOWER 51:10 brug; STABLES 5:21 brug; STABLES 5:24 brug; INN 64:30 brug; INN 64:31 brug; S.EAST TOWER 65:33 brug; EAST PASSAGE 66:5 gå; NORTH PASSAGE 72:4 skyd; SMITHY 7:27 brug; N.WEST TOWER 10:24 brug; S.WEST TOWER 15:14 brug; GRANARY 19:27 brug; S.EAST TOWER 65:32 brug; STAIRWELL 24:25 brug |
| STORES 62:36 brug | STORES 62:192 skyd | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke STORES 62:192 skyd; SPIRITS' ABODE 78:192 skyd) |
| STORES 62:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| STAIRCASE 80:11 brug | SPIRITS' ABODE 78:192 skyd | ja, hvis den ånd springes over |
| N.EAST TOWER 67:10 brug | S.EAST TOWER 65:29 brug | ja, med noget af: KING'S SOLAR 18:6 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:12 brug; N.EAST TOWER 67:13 brug; N.EAST TOWER 67:14 brug |
| N.EAST TOWER 67:14 brug | S.EAST TOWER 65:29 brug | ja, med noget af: KING'S SOLAR 18:6 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:12 brug; N.EAST TOWER 67:13 brug |
| N.WEST TOWER 76:170 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| SPIRITS' ABODE 78:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| SPIRITS' ABODE 78:170 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| SPIRITS' ABODE 78:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| WIZARD'S HUT 4:7 brug | CAVERN 84:11 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke CAVERN 84:11 brug; VAULT VESTIBULE 28:10 brug; PENTACLE VAULT 29:18 brug) |
| N.WEST TOWER 37:13 brug |  | nej (bevist af data) |
| LIBRARY 44:25 brug |  | nej (bevist af data) |
| LIBRARY 44:41 gå |  | nej (bevist af data) |
| ARMOURY 77:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| N.WEST TOWER 53:24 skyd | N.WEST TOWER 53:16 brug | ja, med noget af: N.WEST TOWER 10:16 brug; N.WEST TOWER 10:17 brug; N.WEST TOWER 10:18 brug; N.WEST TOWER 10:25 brug; N.WEST TOWER 10:28 brug; S.EAST TOWER 13:13 brug; S.EAST TOWER 13:17 brug; S.EAST TOWER 13:20 brug; S.WEST TOWER 15:20 brug; STAIRWELL 24:23 brug; N.WEST TOWER 37:16 brug; N.WEST TOWER 37:24 brug; HAY BARN 3:34 brug; LIBRARY 44:25 brug; S.EAST TOWER 49:16 brug; WIZARD'S HUT 4:14 brug; N.EAST TOWER 51:10 brug; N.EAST TOWER 51:11 brug; N.EAST TOWER 51:17 brug; N.WEST TOWER 53:20 skyd; STABLES 5:21 brug; STABLES 5:24 brug; INN 64:30 brug; INN 64:31 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:14 brug; SMITHY 7:27 brug; N.EAST TOWER 8:27 brug |
| N.WEST TOWER 53:16 brug | DISPLAY CHAMBER 60:32 brug | ja, med noget af: N.WEST TOWER 10:16 brug; N.WEST TOWER 10:17 brug; N.WEST TOWER 10:18 brug; N.WEST TOWER 10:25 brug; N.WEST TOWER 10:28 brug; S.EAST TOWER 13:13 brug; S.EAST TOWER 13:17 brug; S.EAST TOWER 13:20 brug; S.WEST TOWER 15:20 brug; STAIRWELL 24:23 brug; N.WEST TOWER 37:16 brug; N.WEST TOWER 37:24 brug; HAY BARN 3:34 brug; LIBRARY 44:25 brug; S.EAST TOWER 49:16 brug; WIZARD'S HUT 4:14 brug; N.EAST TOWER 51:10 brug; N.EAST TOWER 51:11 brug; N.EAST TOWER 51:17 brug; N.WEST TOWER 53:20 skyd; STABLES 5:21 brug; STABLES 5:24 brug; INN 64:30 brug; INN 64:31 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:14 brug; SMITHY 7:27 brug; N.EAST TOWER 8:27 brug |
| JUNK ROOM 61:22 brug |  | nej (bevist af data) |
| GATEHOUSE 20:30 brug |  | nej (bevist af data) |
| GRANARY 19:3 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| GRANARY 19:38 brug | GRANARY 19:48 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke GRANARY 19:48 brug; GRANARY 19:37 brug; GRANARY 19:45 brug; DISPLAY CHAMBER 60:32 brug; VAULT VESTIBULE 28:10 brug; PENTACLE VAULT 29:18 brug) |
| GRANARY 19:48 brug | GRANARY 19:37 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke GRANARY 19:37 brug; GRANARY 19:45 brug; DISPLAY CHAMBER 60:32 brug; VAULT VESTIBULE 28:10 brug; PENTACLE VAULT 29:18 brug) |
| GRANARY 19:37 brug | GRANARY 19:45 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke GRANARY 19:45 brug; DISPLAY CHAMBER 60:32 brug; VAULT VESTIBULE 28:10 brug; PENTACLE VAULT 29:18 brug) |
| GRANARY 19:45 brug | DISPLAY CHAMBER 60:32 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke DISPLAY CHAMBER 60:32 brug; VAULT VESTIBULE 28:10 brug; PENTACLE VAULT 29:18 brug) |
| GYMNASIUM 43:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| SHRINE 45:35 brug |  | nej (bevist af data) |
| DISPLAY CHAMBER 60:32 brug |  | nej (bevist af data) |
| DRAGON'S LAIR 21:10 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S LAIR 21:11 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S LAIR 21:12 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S LAIR 21:13 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S LAIR 21:17 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S LAIR 21:18 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S HOARD 58:28 brug | DRAGON'S HOARD 58:9 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke DRAGON'S HOARD 58:9 brug; DRAGON'S HOARD 58:29 brug; VAULT VESTIBULE 28:10 brug; PENTACLE VAULT 29:18 brug) |
| DRAGON'S HOARD 58:9 brug |  | nej (bevist af data) |
| DRAGON'S HOARD 58:29 brug |  | nej (bevist af data) |
| DRAGON'S LAIR 21:0 tid |  | ånd eller Magister: højst én af de 26 kan springes over |
| S.EAST TOWER 65:13 brug | KING'S SOLAR 18:6 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke KING'S SOLAR 18:6 brug; KING'S SOLAR 18:188 skyd; S.EAST TOWER 65:24 brug; S.EAST TOWER 65:29 brug; CAVERN 93:5 brug; og 17 til) |
| KING'S SOLAR 18:6 brug | S.EAST TOWER 65:24 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke S.EAST TOWER 65:24 brug; S.EAST TOWER 65:29 brug; CAVERN 93:5 brug; CELLAR STEPS 31:7 brug; DUNGEON 101:0 tid; og 15 til) |
| KING'S SOLAR 18:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| N.EAST TOWER 67:13 brug | S.EAST TOWER 65:29 brug | ja, med noget af: KING'S SOLAR 18:6 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:12 brug; N.EAST TOWER 67:14 brug |
| N.EAST TOWER 67:12 brug | S.EAST TOWER 65:29 brug | ja, med noget af: KING'S SOLAR 18:6 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:13 brug; N.EAST TOWER 67:14 brug |
| S.EAST TOWER 65:24 brug | S.EAST TOWER 65:29 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke S.EAST TOWER 65:29 brug; CAVERN 93:5 brug; CELLAR STEPS 31:7 brug; DUNGEON 101:0 tid; DUNGEON 101:27 skyd; og 14 til) |
| N.EAST TOWER 67:0 tid | S.EAST TOWER 65:29 brug | ja, med noget af: KING'S SOLAR 18:6 brug; S.EAST TOWER 65:33 brug |
| S.EAST TOWER 65:29 brug |  | nej (bevist af data) |
| CAVERN 93:5 brug |  | nej (bevist af data) |
| CELLAR STEPS 31:7 brug | CAVERN 84:11 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke CAVERN 84:11 brug; CAVERN 96:3 brug; CAVERN 95:3 brug; KITCHEN 17:11 brug; CURING ROOM 42:192 skyd; og 2 til) |
| DUNGEON 101:0 tid | DUNGEON 101:27 skyd | ja, hvis den ånd springes over |
| DUNGEON 101:27 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| CAVERN 93:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| CAVERN 84:11 brug |  | nej (bevist af data) |
| CAVERN 84:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| CAVERN 96:3 brug |  | nej (bevist af data) |
| CAVERN 96:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| CAVERN 95:3 brug |  | nej (bevist af data) |
| CAVERN 95:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| KITCHEN 17:11 brug | VAULT VESTIBULE 28:10 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke VAULT VESTIBULE 28:10 brug; PENTACLE VAULT 29:18 brug) |
| CAVERN 94:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| CURING ROOM 42:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| TORTURE CHAMBER 99:170 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| WINE CELLAR 100:170 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| VAULT VESTIBULE 28:10 brug |  | nej (bevist af data) |
| PENTACLE VAULT 29:18 brug |  | nej (bevist af data) |
| MAGISTER 73:17 brug |  | nej (bevist af data) |
| MAGISTER 73:14 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| MAGISTER 73:3 gå |  | nej (bevist af data) |

Taget ud, fordi resten klarer sig uden: CELLAR CORRIDOR 98:7 gå; EAST PASSAGE 66:5 gå; S.EAST TOWER 65:32 brug; S.EAST TOWER 49:16 brug; WILDERNESS 1:52 brug; INN 64:30 brug; INN 64:31 brug; N.EAST TOWER 51:17 brug; S.EAST TOWER 13:20 brug; N.WEST TOWER 37:16 brug; GRANARY 19:27 brug; N.EAST TOWER 51:10 brug; STAIRWELL 24:25 brug; STAIRWELL 24:23 brug; N.EAST TOWER 51:11 brug; N.WEST TOWER 53:18 brug; N.WEST TOWER 53:20 skyd; N.WEST TOWER 37:24 brug; WIZARD'S HUT 4:14 brug; NORTH PASSAGE 72:4 skyd; N.WEST TOWER 10:16 brug; N.WEST TOWER 10:18 brug; N.WEST TOWER 10:17 brug; STABLES 5:21 brug; HAY BARN 3:34 brug.

## Delmål og andre måder: med genvejen 1:59

Ruten er skåret ned: enhver handling, resten kan klare sig uden, er taget ud. For hver af de andre er det prøvet at forbyde den og søge efter en anden vej blandt alle kendte handlinger.

| Handling | Første ting, der ikke kan gøres uden | Kan den undværes? |
|---|---|---|
| WILDERNESS 1:59 brug | WILDERNESS 1:55 skyd | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke WILDERNESS 1:55 skyd; S.EAST TOWER 13:30 brug; S.EAST TOWER 33:11 brug; POTTERY 46:37 brug; N.EAST TOWER 67:10 brug; og 22 til) |
| WILDERNESS 1:55 skyd | S.EAST TOWER 13:23 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke S.EAST TOWER 13:23 brug; IGOR'S CHAMBER 22:8 skyd; S.EAST TOWER 13:30 brug; S.EAST TOWER 33:11 brug; POTTERY 46:37 brug; og 33 til) |
| WILDERNESS 1:28 skyd | COURTYARD 2:30 skyd | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke COURTYARD 2:30 skyd; COURTYARD 2:49 skyd; STAIRCASE 81:14 brug; N.WEST TOWER 76:170 skyd; SPIRITS' ABODE 78:192 skyd) |
| COURTYARD 2:30 skyd | COURTYARD 2:49 skyd | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke COURTYARD 2:49 skyd; SPIRITS' ABODE 78:192 skyd) |
| COURTYARD 2:49 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| S.EAST TOWER 13:23 brug | IGOR'S CHAMBER 22:8 skyd | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke IGOR'S CHAMBER 22:8 skyd; SPIRITS' ABODE 78:192 skyd) |
| IGOR'S CHAMBER 22:8 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| S.WEST TOWER 15:14 brug | GREAT HALL 6:192 skyd | ja, med noget af: BELLTOWER 102:12 brug; BELLTOWER 102:16 brug; N.WEST TOWER 10:16 brug; N.WEST TOWER 10:17 brug; N.WEST TOWER 10:18 brug; N.WEST TOWER 10:25 brug; N.WEST TOWER 10:28 brug; S.EAST TOWER 13:13 brug; S.EAST TOWER 13:17 brug; S.EAST TOWER 13:20 brug; S.EAST TOWER 13:32 brug; KITCHEN 17:29 brug; GRANARY 19:38 brug; GRANARY 19:48 brug; WILDERNESS 1:52 brug; WILDERNESS 1:56 skyd; WILDERNESS 1:59 brug; GATEHOUSE 20:30 brug; IGOR'S CHAMBER 22:29 brug; IGOR'S CHAMBER 22:37 brug; STAIRWELL 24:23 brug; STAIRWELL 24:25 brug; HOT BATHS 27:20 brug; COURTYARD 2:11 brug; N.WEST TOWER 37:13 brug; N.WEST TOWER 37:16 brug; N.WEST TOWER 37:24 brug; HAY BARN 3:34 brug; LIBRARY 44:25 brug; LIBRARY 44:41 gå; SHRINE 45:35 brug; S.EAST TOWER 49:16 brug; WIZARD'S HUT 4:14 brug; WIZARD'S HUT 4:7 brug; N.EAST TOWER 51:10 brug; N.EAST TOWER 51:11 brug; N.EAST TOWER 51:17 brug; N.WEST TOWER 53:20 skyd; N.WEST TOWER 53:24 skyd; DRAGON'S HOARD 58:28 brug; DRAGON'S HOARD 58:9 brug; STABLES 5:21 brug; STABLES 5:24 brug; JUNK ROOM 61:22 brug; INN 64:30 brug; INN 64:31 brug; S.EAST TOWER 65:32 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:21 brug; SMITHY 7:27 brug; STAIRCASE 80:11 brug; CAVERN 84:11 brug; N.EAST TOWER 8:27 brug; CAVERN 93:5 brug; CAVERN 94:5 brug; CAVERN 95:3 brug; CAVERN 96:3 brug |
| GREAT HALL 6:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| HAY BARN 3:3 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| N.EAST TOWER 8:22 brug | HOT BATHS 27:170 skyd | ja, hvis den ånd springes over |
| HOT BATHS 27:170 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| N.WEST TOWER 10:24 brug | VAULT VESTIBULE 28:192 skyd | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke VAULT VESTIBULE 28:192 skyd; SPIRITS' ABODE 78:192 skyd) |
| VAULT VESTIBULE 28:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| N.WEST TOWER 10:22 skyd | SPIRITS' ABODE 78:192 skyd | ja, hvis den ånd springes over |
| S.EAST TOWER 13:30 brug | S.EAST TOWER 33:11 brug | ja, med noget af: BELLTOWER 102:12 brug; BELLTOWER 102:16 brug; N.WEST TOWER 10:16 brug; N.WEST TOWER 10:17 brug; N.WEST TOWER 10:18 brug; N.WEST TOWER 10:25 brug; N.WEST TOWER 10:28 brug; S.EAST TOWER 13:13 brug; S.EAST TOWER 13:17 brug; S.EAST TOWER 13:20 brug; S.EAST TOWER 13:32 brug; S.WEST TOWER 15:20 brug; KITCHEN 17:29 brug; GRANARY 19:38 brug; GRANARY 19:48 brug; WILDERNESS 1:56 skyd; IGOR'S CHAMBER 22:29 brug; IGOR'S CHAMBER 22:37 brug; HOT BATHS 27:20 brug; COURTYARD 2:11 brug; N.WEST TOWER 37:24 brug; HAY BARN 3:34 brug; N.EAST TOWER 51:11 brug; N.EAST TOWER 51:17 brug; N.WEST TOWER 53:20 skyd; N.WEST TOWER 53:24 skyd; STABLES 5:21 brug; STABLES 5:24 brug; JUNK ROOM 61:22 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:21 brug; SMITHY 7:27 brug; STAIRCASE 80:11 brug; N.EAST TOWER 8:27 brug; CAVERN 94:5 brug; CAVERN 95:3 brug; N.WEST TOWER 10:24 brug; STAIRWELL 11:22 brug; S.WEST TOWER 15:14 brug; GRANARY 19:37 brug; GRANARY 19:45 brug; WILDERNESS 1:52 brug; WILDERNESS 1:59 brug; GATEHOUSE 20:30 brug; STAIRWELL 24:23 brug; VAULT VESTIBULE 28:10 brug; VAULT VESTIBULE 28:11 brug; PENTACLE VAULT 29:18 brug; N.WEST TOWER 37:13 brug; N.WEST TOWER 37:16 brug; LIBRARY 44:25 brug; LIBRARY 44:41 gå; SHRINE 45:35 brug; S.EAST TOWER 49:16 brug; WIZARD'S HUT 4:14 brug; WIZARD'S HUT 4:7 brug; N.EAST TOWER 51:10 brug; N.WEST TOWER 53:16 brug; DRAGON'S HOARD 58:28 brug; DRAGON'S HOARD 58:9 brug; DISPLAY CHAMBER 60:19 brug; DISPLAY CHAMBER 60:32 brug; INN 64:30 brug; INN 64:31 brug; S.EAST TOWER 65:32 brug; EAST PASSAGE 66:5 gå; CAVERN 84:11 brug; CAVERN 93:5 brug; CAVERN 96:3 brug |
| S.EAST TOWER 33:11 brug | POTTERY 46:37 brug | ja, med noget af: BELLTOWER 102:12 brug; BELLTOWER 102:16 brug; N.WEST TOWER 10:16 brug; N.WEST TOWER 10:17 brug; N.WEST TOWER 10:18 brug; N.WEST TOWER 10:25 brug; N.WEST TOWER 10:28 brug; S.EAST TOWER 13:13 brug; S.EAST TOWER 13:17 brug; S.EAST TOWER 13:20 brug; S.EAST TOWER 13:32 brug; S.WEST TOWER 15:20 brug; KITCHEN 17:29 brug; IGOR'S CHAMBER 22:29 brug; IGOR'S CHAMBER 22:37 brug; STAIRWELL 24:23 brug; STAIRWELL 24:25 brug; HOT BATHS 27:20 brug; COURTYARD 2:11 brug; HAY BARN 3:34 brug; N.EAST TOWER 51:10 brug; N.EAST TOWER 51:17 brug; STABLES 5:21 brug; STABLES 5:24 brug; INN 64:30 brug; INN 64:31 brug; S.EAST TOWER 65:32 brug; S.EAST TOWER 65:33 brug; EAST PASSAGE 66:5 gå; N.EAST TOWER 67:21 brug; SMITHY 7:27 brug; STAIRCASE 82:16 brug; N.EAST TOWER 8:27 brug; CAVERN 94:5 brug; CAVERN 95:3 brug; N.WEST TOWER 10:24 brug; S.WEST TOWER 15:14 brug; GRANARY 19:38 brug; GRANARY 19:48 brug; WILDERNESS 1:56 skyd; VAULT VESTIBULE 28:10 brug; VAULT VESTIBULE 28:11 brug; PENTACLE VAULT 29:18 brug; N.WEST TOWER 37:24 brug; N.EAST TOWER 51:11 brug; N.WEST TOWER 53:20 skyd; N.WEST TOWER 53:24 skyd; STAIRCASE 80:11 brug; GRANARY 19:37 brug; GRANARY 19:45 brug; GATEHOUSE 20:30 brug; N.WEST TOWER 37:13 brug; N.WEST TOWER 37:16 brug; LIBRARY 44:25 brug; LIBRARY 44:41 gå; SHRINE 45:35 brug; N.WEST TOWER 53:16 brug; DISPLAY CHAMBER 60:19 brug |
| POTTERY 46:37 brug | HOSPITAL 14:192 skyd | ja, med noget af: BELLTOWER 102:12 brug; BELLTOWER 102:16 brug; N.WEST TOWER 10:16 brug; N.WEST TOWER 10:17 brug; N.WEST TOWER 10:18 brug; N.WEST TOWER 10:25 brug; N.WEST TOWER 10:28 brug; S.EAST TOWER 13:13 brug; S.EAST TOWER 13:17 brug; S.EAST TOWER 13:20 brug; S.EAST TOWER 13:32 brug; S.WEST TOWER 15:20 brug; KITCHEN 17:29 brug; IGOR'S CHAMBER 22:29 brug; IGOR'S CHAMBER 22:37 brug; STAIRWELL 24:23 brug; STAIRWELL 24:25 brug; HOT BATHS 27:20 brug; COURTYARD 2:11 brug; HAY BARN 3:34 brug; N.EAST TOWER 51:10 brug; N.EAST TOWER 51:17 brug; STABLES 5:21 brug; STABLES 5:24 brug; INN 64:30 brug; INN 64:31 brug; S.EAST TOWER 65:32 brug; S.EAST TOWER 65:33 brug; EAST PASSAGE 66:5 gå; N.EAST TOWER 67:21 brug; SMITHY 7:27 brug; STAIRCASE 82:16 brug; N.EAST TOWER 8:27 brug; CAVERN 94:5 brug; CAVERN 95:3 brug; N.WEST TOWER 10:24 brug; S.WEST TOWER 15:14 brug; GRANARY 19:38 brug; GRANARY 19:48 brug; WILDERNESS 1:56 skyd; VAULT VESTIBULE 28:10 brug; VAULT VESTIBULE 28:11 brug; PENTACLE VAULT 29:18 brug; N.WEST TOWER 37:24 brug; N.EAST TOWER 51:11 brug; N.WEST TOWER 53:20 skyd; N.WEST TOWER 53:24 skyd; STAIRCASE 80:11 brug; GRANARY 19:37 brug; GRANARY 19:45 brug; GATEHOUSE 20:30 brug; N.WEST TOWER 37:13 brug; N.WEST TOWER 37:16 brug; LIBRARY 44:25 brug; LIBRARY 44:41 gå; SHRINE 45:35 brug; N.WEST TOWER 53:16 brug; DISPLAY CHAMBER 60:19 brug |
| HOSPITAL 14:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| STAIRCASE 81:14 brug | N.EAST TOWER 67:10 brug | ja, med noget af: N.EAST TOWER 51:11 brug; N.EAST TOWER 51:17 brug; N.WEST TOWER 53:20 skyd; N.WEST TOWER 53:24 skyd; JUNK ROOM 61:22 brug; BARRACKS 75:40 brug; STAIRCASE 82:16 brug; N.EAST TOWER 8:27 brug; CAVERN 93:5 brug; CELLAR CORRIDOR 98:7 gå; BELLTOWER 102:12 brug; BELLTOWER 102:16 brug; N.WEST TOWER 10:16 brug; N.WEST TOWER 10:17 brug; N.WEST TOWER 10:18 brug; N.WEST TOWER 10:25 brug; N.WEST TOWER 10:28 brug; S.EAST TOWER 13:13 brug; S.EAST TOWER 13:17 brug; S.EAST TOWER 13:20 brug; S.EAST TOWER 13:32 brug; S.WEST TOWER 15:20 brug; KITCHEN 17:29 brug; GRANARY 19:38 brug; GRANARY 19:48 brug; WILDERNESS 1:52 brug; WILDERNESS 1:56 skyd; WILDERNESS 1:59 brug; GATEHOUSE 20:30 brug; IGOR'S CHAMBER 22:29 brug; IGOR'S CHAMBER 22:37 brug; STAIRWELL 24:23 brug; STAIRWELL 24:25 brug; HOT BATHS 27:20 brug; COURTYARD 2:11 brug; N.WEST TOWER 37:13 brug; N.WEST TOWER 37:16 brug; N.WEST TOWER 37:24 brug; HAY BARN 3:34 brug; LIBRARY 44:25 brug; LIBRARY 44:41 gå; SHRINE 45:35 brug; S.EAST TOWER 49:16 brug; WIZARD'S HUT 4:14 brug; WIZARD'S HUT 4:7 brug; N.EAST TOWER 51:10 brug; N.WEST TOWER 53:16 brug; DRAGON'S HOARD 58:28 brug; DRAGON'S HOARD 58:9 brug; STABLES 5:21 brug; STABLES 5:24 brug; DISPLAY CHAMBER 60:19 brug; INN 64:30 brug; INN 64:31 brug; S.EAST TOWER 65:32 brug; S.EAST TOWER 65:33 brug; SMITHY 7:27 brug; STAIRCASE 80:11 brug; CAVERN 84:11 brug; CAVERN 94:5 brug; CAVERN 95:3 brug; N.WEST TOWER 10:24 brug; S.WEST TOWER 15:14 brug; GRANARY 19:37 brug; GRANARY 19:45 brug; VAULT VESTIBULE 28:10 brug; VAULT VESTIBULE 28:11 brug; PENTACLE VAULT 29:18 brug; DRAGON'S HOARD 58:29 brug; DISPLAY CHAMBER 60:32 brug; CAVERN 96:3 brug |
| STORES 62:36 brug | STORES 62:192 skyd | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke STORES 62:192 skyd; SPIRITS' ABODE 78:192 skyd) |
| STORES 62:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| N.EAST TOWER 67:10 brug | S.EAST TOWER 65:29 brug | ja, med noget af: KING'S SOLAR 18:6 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:12 brug; N.EAST TOWER 67:13 brug; N.EAST TOWER 67:14 brug; N.EAST TOWER 67:21 brug |
| N.EAST TOWER 67:14 brug | S.EAST TOWER 65:29 brug | ja, med noget af: KING'S SOLAR 18:6 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:12 brug; N.EAST TOWER 67:13 brug; N.EAST TOWER 67:21 brug |
| N.WEST TOWER 76:170 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| SPIRITS' ABODE 78:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| SPIRITS' ABODE 78:170 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| SPIRITS' ABODE 78:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| ARMOURY 77:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| GRANARY 19:3 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| GYMNASIUM 43:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| DRAGON'S LAIR 21:10 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S LAIR 21:11 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S LAIR 21:12 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S LAIR 21:13 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S LAIR 21:17 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S LAIR 21:18 skyd | DRAGON'S LAIR 21:0 tid | ja, hvis den ånd springes over |
| DRAGON'S LAIR 21:0 tid |  | ånd eller Magister: højst én af de 26 kan springes over |
| S.EAST TOWER 65:13 brug | KING'S SOLAR 18:6 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke KING'S SOLAR 18:6 brug; KING'S SOLAR 18:188 skyd; S.EAST TOWER 65:24 brug; S.EAST TOWER 65:29 brug) |
| KING'S SOLAR 18:6 brug | S.EAST TOWER 65:24 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke S.EAST TOWER 65:24 brug; S.EAST TOWER 65:29 brug) |
| KING'S SOLAR 18:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| N.EAST TOWER 67:13 brug | S.EAST TOWER 65:29 brug | ja, med noget af: KING'S SOLAR 18:6 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:12 brug; N.EAST TOWER 67:14 brug; N.EAST TOWER 67:21 brug |
| N.EAST TOWER 67:12 brug | S.EAST TOWER 65:29 brug | ja, med noget af: KING'S SOLAR 18:6 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:10 brug; N.EAST TOWER 67:13 brug; N.EAST TOWER 67:14 brug; N.EAST TOWER 67:21 brug |
| S.EAST TOWER 65:24 brug | S.EAST TOWER 65:29 brug | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke S.EAST TOWER 65:29 brug) |
| N.EAST TOWER 67:0 tid | S.EAST TOWER 65:29 brug | ja, med noget af: KING'S SOLAR 18:6 brug; S.EAST TOWER 65:33 brug; N.EAST TOWER 67:21 brug |
| S.EAST TOWER 65:29 brug |  | nej (bevist af data) |
| CELLAR STEPS 31:7 brug | CURING ROOM 42:192 skyd | ikke afgjort: søgningen fandt ingen vej (vilkårlig rækkefølge; nåede så ikke CURING ROOM 42:192 skyd) |
| DUNGEON 101:0 tid | DUNGEON 101:27 skyd | ja, hvis den ånd springes over |
| DUNGEON 101:27 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| CAVERN 93:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| CAVERN 84:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| CAVERN 96:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| CAVERN 95:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| CAVERN 94:188 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| CURING ROOM 42:192 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| TORTURE CHAMBER 99:170 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| WINE CELLAR 100:170 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| MAGISTER 73:17 brug |  | nej (bevist af data) |
| MAGISTER 73:14 skyd |  | ånd eller Magister: højst én af de 26 kan springes over |
| MAGISTER 73:3 gå |  | nej (bevist af data) |

Taget ud, fordi resten klarer sig uden: CELLAR CORRIDOR 98:7 gå; EAST PASSAGE 66:5 gå; S.EAST TOWER 65:32 brug; S.EAST TOWER 49:16 brug; N.EAST TOWER 51:17 brug; S.EAST TOWER 13:20 brug; N.WEST TOWER 37:16 brug; N.EAST TOWER 51:10 brug; STAIRWELL 24:25 brug; STAIRWELL 24:23 brug; N.EAST TOWER 51:11 brug; N.WEST TOWER 53:16 brug; N.WEST TOWER 53:24 skyd; N.WEST TOWER 53:18 brug; N.WEST TOWER 53:20 skyd; N.WEST TOWER 37:24 brug; LIBRARY 44:41 gå; LIBRARY 44:25 brug; N.WEST TOWER 37:13 brug; WIZARD'S HUT 4:7 brug; NORTH PASSAGE 72:4 skyd; STAIRCASE 80:11 brug; N.WEST TOWER 10:16 brug; N.WEST TOWER 10:18 brug; N.WEST TOWER 10:17 brug; HOT BATHS 27:20 brug; STABLES 5:21 brug; IGOR'S CHAMBER 22:29 brug; S.EAST TOWER 13:32 brug; WILDERNESS 1:56 skyd.

## Blokader, der ændrer hvor man kan gå

Hver handling er prøvet i reglerne: arealerne, den rører, er gennemsøgt fra alle indgange før og efter.

| Hvor | Hvad | Åbner | Lukker | Betingelser | Uden den er disse umulige |
|---|---|---|---|---|---|
| WILDERNESS 1:28 skyd | flytter ting i WILDERNESS (1), GATEHOUSE (20) | GATEHOUSE (20) → WILDERNESS (1)<br>WILDERNESS (1) → CAVERN (96)<br>WILDERNESS (1) → COURTYARD (2) ved skyd 28<br>WILDERNESS (1) → GATEHOUSE (20)<br>WILDERNESS (1) → WIZARD'S HUT (4)<br>WILDERNESS (1): brug 52 kan bruges og 3 til |  | bit 17 er sat |  |
| COURTYARD 2:56 brug | nøgle 1 | WIZARD'S HUT (4): brug 21 kan bruges | COURTYARD (2): brug 56 kan bruges<br>STAIRWELL (11) → OUBLIETTE (97)<br>STAIRWELL (11) → STAIRWELL (23)<br>STAIRWELL (24) → STAIRWELL (11) | helten er prinsen<br>helten er prinsessen |  |
| BELLTOWER 102:12 brug | flytter ting i BELLTOWER (102) | BELLTOWER (102): brug 16 kan bruges | BELLTOWER (102): brug 12 kan bruges |  | PENTACLE VAULT (29), CAPTIVE (74) |
| BELLTOWER 102:16 brug | pentacle (bit 26) |  | BELLTOWER (102): brug 16 kan bruges |  | PENTACLE VAULT (29), CAPTIVE (74) |
| S.EAST TOWER 13:32 brug | vej S.EAST TOWER (13) → KITCHEN (17) | S.EAST TOWER (13) → KITCHEN (17)<br>S.EAST TOWER (13): brug 33 kan bruges | S.EAST TOWER (13): brug 32 kan bruges |  | KITCHEN (17), IGOR'S CHAMBER (22), LARDER (32) |
| S.EAST TOWER 13:23 brug | vej S.EAST TOWER (13) → IGOR'S CHAMBER (22) | S.EAST TOWER (13) → IGOR'S CHAMBER (22)<br>S.EAST TOWER (13): brug 24 kan bruges | S.EAST TOWER (13): brug 23 kan bruges | nøgle 9 er fundet | IGOR'S CHAMBER (22) |
| S.WEST TOWER 15:14 brug | vej GREAT HALL (6) → S.WEST TOWER (15) | GREAT HALL (6) → S.WEST TOWER (15)<br>S.WEST TOWER (15) → GREAT HALL (6)<br>S.WEST TOWER (15): brug 18 kan bruges<br>S.WEST TOWER (15): brug 19 kan bruges<br>S.WEST TOWER (15): brug 20 kan bruges<br>S.WEST TOWER (15): brug 21 kan bruges og 2 til | GREAT HALL (6): brug 31 kan bruges<br>GREAT HALL (6): brug 34 kan bruges<br>S.WEST TOWER (15): brug 13 kan bruges<br>S.WEST TOWER (15): brug 14 kan bruges<br>S.WEST TOWER (15): brug 16 kan bruges<br>S.WEST TOWER (15): brug 17 kan bruges |  |  |
| HAY BARN 3:34 brug | nøgle 8 | S.EAST TOWER (65): brug 33 kan bruges<br>STAIRWELL (24) → STAIRWELL (11)<br>STAIRWELL (24): brug 25 kan bruges | HAY BARN (3): brug 31 kan bruges<br>HAY BARN (3): brug 32 kan bruges<br>HAY BARN (3): brug 33 kan bruges<br>HAY BARN (3): brug 34 kan bruges |  |  |
| COURTYARD 2:11 brug | nøgle 4 | N.WEST TOWER (37): brug 13 kan bruges | COURTYARD (2): brug 11 kan bruges | bit 19 er ikke sat<br>helten er prinsen<br>helten er prinsessen | LIBRARY (44), SHRINE (45), MAGISTER (73), CAPTIVE (74) |
| N.EAST TOWER 8:22 brug | vej N.EAST TOWER (8) → HOT BATHS (27); vej HOT BATHS (27) → N.EAST TOWER (8) | HOT BATHS (27) → N.EAST TOWER (8)<br>N.EAST TOWER (8) → HOT BATHS (27)<br>N.EAST TOWER (8): brug 23 kan bruges | HOT BATHS (27): brug 26 kan bruges<br>N.EAST TOWER (8): brug 22 kan bruges |  |  |
| HOT BATHS 27:20 brug | vej HOT BATHS (27) → CAVERN (94) | HOT BATHS (27) → CAVERN (94) | HOT BATHS (27): brug 20 kan bruges | objekt 15 er ikke synligt |  |
| N.WEST TOWER 10:24 brug | vej N.WEST TOWER (10) → VAULT VESTIBULE (28) | N.WEST TOWER (10) → VAULT VESTIBULE (28)<br>N.WEST TOWER (10): brug 25 kan bruges | N.WEST TOWER (10): brug 24 kan bruges |  | VAULT VESTIBULE (28), PENTACLE VAULT (29), CAPTIVE (74) |
| VAULT VESTIBULE 28:11 brug | nøgle 10 | S.EAST TOWER (13): brug 30 kan bruges<br>STAIRWELL (11) → OUBLIETTE (97)<br>STAIRWELL (11) → STAIRWELL (23)<br>STAIRWELL (11): brug 22 kan bruges | VAULT VESTIBULE (28): brug 11 kan bruges<br>VAULT VESTIBULE (28): brug 12 kan bruges<br>VAULT VESTIBULE (28): brug 13 kan bruges<br>VAULT VESTIBULE (28): brug 14 kan bruges | helten er prinsen<br>helten er prinsessen |  |
| N.WEST TOWER 10:22 skyd | flytter ting i N.WEST TOWER (10) | N.WEST TOWER (10): brug 18 kan bruges | N.WEST TOWER (10): skyd 22 kan bruges |  | GUARD ROOM (30) |
| N.WEST TOWER 10:18 brug | vej N.WEST TOWER (10) → GUARD ROOM (30) | N.WEST TOWER (10) → GUARD ROOM (30)<br>N.WEST TOWER (10): brug 23 kan bruges | N.WEST TOWER (10): brug 18 kan bruges | objekt 22 er ikke synligt | GUARD ROOM (30) |
| N.WEST TOWER 10:16 brug | flytter ting i N.WEST TOWER (10) | N.WEST TOWER (10) → GUARD ROOM (30)<br>N.WEST TOWER (10) → NORTH PASSAGE (9)<br>N.WEST TOWER (10) → VAULT VESTIBULE (28)<br>N.WEST TOWER (10) → WEST PASSAGE (16)<br>N.WEST TOWER (10): brug 25 kan bruges<br>N.WEST TOWER (10): brug 28 kan bruges | N.WEST TOWER (10): brug 16 kan bruges | objekt 15 er synligt |  |
| S.EAST TOWER 13:30 brug | vej STAIRWELL (11) → S.EAST TOWER (13); vej S.EAST TOWER (13) → STAIRWELL (11) | S.EAST TOWER (13) → STAIRWELL (11)<br>S.EAST TOWER (13): brug 29 kan bruges<br>S.EAST TOWER (13): brug 31 kan bruges<br>STAIRWELL (11) → S.EAST TOWER (13) | S.EAST TOWER (13): brug 30 kan bruges<br>STAIRWELL (11): brug 22 kan bruges | nøgle 10 er fundet |  |
| S.EAST TOWER 33:11 brug | vej S.EAST TOWER (33) → POTTERY (46) | S.EAST TOWER (33) → POTTERY (46)<br>S.EAST TOWER (33): brug 14 kan bruges | S.EAST TOWER (33): brug 11 kan bruges | styrken ≥ 19 | POTTERY (46) |
| POTTERY 46:37 brug | stenrejse slået til | ARMOURY (77) → CURING ROOM (42) ved skyd 3<br>ARMOURY (77) → N.WEST TOWER (37) ved skyd 4<br>BALLROOM (59) → S.WEST TOWER (70) ved skyd 25<br>BALLROOM (59) → S.WEST TOWER (70) ved skyd 27<br>BARRACKS (75) → STAIRCASE (82) ved skyd 5<br>BELLTOWER (102) → CHAPEL (83) ved skyd 2 og 208 til | POTTERY (46): brug 37 kan bruges<br>STAIRWELL (11) → OUBLIETTE (97)<br>STAIRWELL (11) → S.EAST TOWER (13)<br>STAIRWELL (11) → STAIRWELL (23) | stenrejse (bit 30) er ikke aktiv |  |
| STAIRCASE 81:14 brug | vej STAIRCASE (81) → STAIRCASE (82); vej STAIRCASE (82) → STAIRCASE (81) | STAIRCASE (81) → STAIRCASE (82)<br>STAIRCASE (81) → STAIRCASE (82) ved skyd 3<br>STAIRCASE (81): brug 13 kan bruges<br>STAIRCASE (82) → STAIRCASE (81)<br>STAIRCASE (82) → STAIRCASE (81) ved skyd 2 | STAIRCASE (81): brug 14 kan bruges<br>STAIRCASE (82): brug 16 kan bruges | nøgle 5 er fundet |  |
| STORES 62:36 brug | vej STORES (62) → PRIEST HOLE (63) | STORES (62) → N.EAST TOWER (51)<br>STORES (62) → N.EAST TOWER (51) ved skyd 2<br>STORES (62) → PRIEST HOLE (63)<br>STORES (62) → STAIRCASE (82)<br>STORES (62) → STAIRCASE (82) ved skyd 6<br>STORES (62): brug 34 kan bruges og 6 til | STORES (62): brug 36 kan bruges |  | PRIEST HOLE (63) |
| STAIRCASE 80:11 brug | vej HOT BATHS (27) → STAIRCASE (80); vej STAIRCASE (80) → HOT BATHS (27) | HOT BATHS (27) → STAIRCASE (80)<br>HOT BATHS (27) → STAIRCASE (80) ved skyd 4<br>STAIRCASE (80) → HOT BATHS (27)<br>STAIRCASE (80) → HOT BATHS (27) ved skyd 3 | STAIRCASE (80): brug 10 kan bruges<br>STAIRCASE (80): brug 11 kan bruges |  |  |
| WIZARD'S HUT 4:7 brug | vej WIZARD'S HUT (4) → CAVERN (84) | WIZARD'S HUT (4) → CAVERN (84) | WIZARD'S HUT (4): brug 7 kan bruges |  |  |
| N.WEST TOWER 37:13 brug | vej N.WEST TOWER (37) → LIBRARY (44) | N.WEST TOWER (37) → LIBRARY (44)<br>N.WEST TOWER (37) → LIBRARY (44) ved skyd 9<br>N.WEST TOWER (37): brug 12 kan bruges | N.WEST TOWER (37): brug 13 kan bruges | nøgle 4 er fundet | LIBRARY (44), SHRINE (45), MAGISTER (73), CAPTIVE (74) |
| LIBRARY 44:25 brug | vej LIBRARY (44) → LIBRARY (44); vej LIBRARY (44) → SHRINE (45) | LIBRARY (44) → SHRINE (45) |  |  | SHRINE (45), MAGISTER (73), CAPTIVE (74) |
| LIBRARY 44:41 gå | mad eller tæller |  |  | bit 28 er ikke sat | SHRINE (45), MAGISTER (73), CAPTIVE (74) |
| N.WEST TOWER 37:24 brug | vej N.WEST TOWER (37) → CURING ROOM (42) | N.WEST TOWER (37) → CURING ROOM (42)<br>N.WEST TOWER (37) → CURING ROOM (42) ved skyd 5<br>N.WEST TOWER (37): brug 25 kan bruges | N.WEST TOWER (37): brug 24 kan bruges |  |  |
| N.WEST TOWER 53:18 brug | flytter ting i N.WEST TOWER (53) | N.WEST TOWER (53) → JUNK ROOM (61)<br>N.WEST TOWER (53): brug 19 kan bruges | N.WEST TOWER (53): brug 18 kan bruges<br>N.WEST TOWER (53): brug 21 kan bruges | objekt 21 er synligt |  |
| N.WEST TOWER 53:16 brug | vej N.WEST TOWER (53) → DISPLAY CHAMBER (60); vej DISPLAY CHAMBER (60) → N.WEST TOWER (53) | DISPLAY CHAMBER (60) → N.WEST TOWER (53)<br>DISPLAY CHAMBER (60) → N.WEST TOWER (53) ved skyd 2<br>N.WEST TOWER (53) → DISPLAY CHAMBER (60)<br>N.WEST TOWER (53) → DISPLAY CHAMBER (60) ved skyd 6<br>N.WEST TOWER (53): brug 17 kan bruges | DISPLAY CHAMBER (60): brug 34 kan bruges<br>N.WEST TOWER (53): brug 16 kan bruges | objekt 24 er ikke synligt |  |
| JUNK ROOM 61:22 brug | pentacle (bit 23) |  | JUNK ROOM (61): brug 22 kan bruges |  | PENTACLE VAULT (29), CAPTIVE (74) |
| STAIRWELL 24:23 brug | vej STAIRWELL (23) → S.EAST TOWER (49); vej STAIRWELL (24) → S.EAST TOWER (49); vej S.EAST TOWER (49) → STAIRWELL (24) | S.EAST TOWER (49) → STAIRWELL (24)<br>S.EAST TOWER (49) → STAIRWELL (24) ved skyd 2<br>S.EAST TOWER (49): brug 12 kan bruges<br>STAIRWELL (23) → S.EAST TOWER (33)<br>STAIRWELL (23) → S.EAST TOWER (33) ved skyd 7<br>STAIRWELL (23) → S.EAST TOWER (49) ved skyd 8 og 8 til | S.EAST TOWER (49): brug 13 kan bruges<br>STAIRWELL (24): brug 23 kan bruges | nøgle 5 er fundet |  |
| STAIRWELL 24:25 brug | vej S.EAST TOWER (65) → STAIRWELL (24) | S.EAST TOWER (65) → STAIRWELL (24)<br>S.EAST TOWER (65) → STAIRWELL (24) ved skyd 2<br>S.EAST TOWER (65): brug 32 kan bruges<br>STAIRWELL (24) → S.EAST TOWER (65) | S.EAST TOWER (65): brug 33 kan bruges<br>STAIRWELL (24): brug 25 kan bruges | nøgle 8 er fundet |  |
| N.EAST TOWER 51:10 brug | flytter ting i N.EAST TOWER (51) | N.EAST TOWER (51) → EAST PASSAGE (50)<br>N.EAST TOWER (51) → NORTH PASSAGE (52)<br>N.EAST TOWER (51) → NORTH PASSAGE (52) ved skyd 4<br>N.EAST TOWER (51) → STORES (62)<br>N.EAST TOWER (51) → STORES (62) ved skyd 6<br>N.EAST TOWER (51): tid 0 kan bruges | N.EAST TOWER (51): brug 10 kan bruges | objekt 14 er synligt |  |
| GATEHOUSE 20:30 brug | pentacle (bit 22) |  | GATEHOUSE (20): brug 30 kan bruges |  | PENTACLE VAULT (29), CAPTIVE (74) |
| GRANARY 19:45 brug | flytter ting i GRANARY (19) | DISPLAY CHAMBER (60) → GRANARY (19) ved skyd 3<br>GRANARY (19) → DISPLAY CHAMBER (60) ved tid 0<br>GRANARY (19): brug 27 kan bruges<br>GRANARY (19): brug 28 kan bruges<br>GRANARY (19): brug 29 kan bruges<br>GRANARY (19): brug 30 kan bruges og 3 til | GRANARY (19) → N.WEST TOWER (76)<br>GRANARY (19) → N.WEST TOWER (76) ved skyd 12<br>GRANARY (19) → SPIRITS' ABODE (78)<br>GRANARY (19) → SPIRITS' ABODE (78) ved skyd 2<br>GRANARY (19): brug 42 kan bruges<br>GRANARY (19): brug 43 kan bruges og 3 til |  |  |
| GRANARY 19:27 brug | flytter ting i GRANARY (19) | GRANARY (19) → DISPLAY CHAMBER (60) ved brug 26<br>GRANARY (19) → N.WEST TOWER (76)<br>GRANARY (19) → N.WEST TOWER (76) ved skyd 12<br>GRANARY (19) → SPIRITS' ABODE (78)<br>GRANARY (19) → SPIRITS' ABODE (78) ved skyd 2<br>GRANARY (19): brug 26 kan bruges og 5 til | GRANARY (19) → DISPLAY CHAMBER (60) ved tid 0<br>GRANARY (19): brug 27 kan bruges<br>GRANARY (19): brug 28 kan bruges | objekt 21 er ikke synligt<br>nøgle 1 er fundet |  |
| N.WEST TOWER 37:16 brug | flytter ting i N.WEST TOWER (37) | N.WEST TOWER (37) → ARMOURY (77)<br>N.WEST TOWER (37) → CURING ROOM (42)<br>N.WEST TOWER (37) → CURING ROOM (42) ved skyd 5<br>N.WEST TOWER (37) → LIBRARY (44)<br>N.WEST TOWER (37) → LIBRARY (44) ved skyd 9<br>N.WEST TOWER (37) → N.WEST TOWER (10) og 4 til | N.WEST TOWER (37): brug 16 kan bruges |  |  |
| S.EAST TOWER 13:20 brug | flytter ting i S.EAST TOWER (13) | S.EAST TOWER (13) → COURTYARD (2)<br>S.EAST TOWER (13) → EAST PASSAGE (12)<br>S.EAST TOWER (13) → IGOR'S CHAMBER (22)<br>S.EAST TOWER (13) → IGOR'S CHAMBER (22) ved skyd 10<br>S.EAST TOWER (13) → KITCHEN (17)<br>S.EAST TOWER (13) → KITCHEN (17) ved skyd 9 og 8 til |  | objekt 16 er synligt<br>objekt 16 er ikke synligt |  |
| N.EAST TOWER 51:17 brug | flytter ting i N.EAST TOWER (51) | N.EAST TOWER (51) → INN (64) | N.EAST TOWER (51): brug 17 kan bruges<br>N.EAST TOWER (51): tid 0 kan bruges |  |  |
| DISPLAY CHAMBER 60:32 brug | pentacle (bit 24) |  | DISPLAY CHAMBER (60): brug 32 kan bruges |  | PENTACLE VAULT (29), CAPTIVE (74) |
| S.EAST TOWER 49:16 brug | flytter ting i S.EAST TOWER (49) | S.EAST TOWER (49) → CARPENTER'S (57)<br>S.EAST TOWER (49) → DRAGON'S LAIR (21)<br>S.EAST TOWER (49) → EAST PASSAGE (50)<br>S.EAST TOWER (49) → EAST PASSAGE (50) ved skyd 3<br>S.EAST TOWER (49) → SOUTH PASSAGE (56)<br>S.EAST TOWER (49) → STAIRWELL (24) og 3 til | S.EAST TOWER (49): brug 16 kan bruges |  |  |
| DRAGON'S HOARD 58:9 brug | flytter ting i DRAGON'S HOARD (58) | DRAGON'S HOARD (58): brug 29 kan bruges | DRAGON'S HOARD (58): brug 28 kan bruges<br>DRAGON'S HOARD (58): brug 9 kan bruges<br>DRAGON'S HOARD (58): skyd 28 kan bruges |  | PENTACLE VAULT (29), CAPTIVE (74) |
| DRAGON'S HOARD 58:29 brug | pentacle (bit 25) |  | DRAGON'S HOARD (58): brug 29 kan bruges |  | PENTACLE VAULT (29), CAPTIVE (74) |
| S.EAST TOWER 65:32 brug | flytter ting i STAIRWELL (24), S.EAST TOWER (65) | S.EAST TOWER (65): brug 33 kan bruges<br>STAIRWELL (24): brug 25 kan bruges | S.EAST TOWER (65) → STAIRWELL (24)<br>S.EAST TOWER (65) → STAIRWELL (24) ved skyd 2<br>S.EAST TOWER (65): brug 32 kan bruges<br>STAIRWELL (24) → S.EAST TOWER (49) ved skyd 2<br>STAIRWELL (24) → S.EAST TOWER (65)<br>STAIRWELL (24) → S.EAST TOWER (65) ved skyd 6 |  |  |
| S.EAST TOWER 65:13 brug | vej S.EAST TOWER (65) → KING'S SOLAR (18) | S.EAST TOWER (65) → KING'S SOLAR (18)<br>S.EAST TOWER (65) → KING'S SOLAR (18) ved skyd 7<br>S.EAST TOWER (65): brug 12 kan bruges | S.EAST TOWER (65): brug 13 kan bruges | nøgle 2 er fundet | KING'S SOLAR (18) |
| S.EAST TOWER 65:24 brug | flytter ting i S.EAST TOWER (65) | S.EAST TOWER (65) → SOUTH PASSAGE (71)<br>S.EAST TOWER (65): brug 29 kan bruges<br>SOUTH PASSAGE (71) → S.EAST TOWER (65) | S.EAST TOWER (65): brug 24 kan bruges |  |  |
| N.EAST TOWER 67:0 tid | flytter ting i N.EAST TOWER (67) | N.EAST TOWER (67) → EAST PASSAGE (66)<br>N.EAST TOWER (67) → EAST PASSAGE (66) ved skyd 2<br>N.EAST TOWER (67) → NORTH PASSAGE (72)<br>N.EAST TOWER (67): brug 10 kan bruges<br>N.EAST TOWER (67): brug 12 kan bruges<br>N.EAST TOWER (67): brug 13 kan bruges og 1 til | N.EAST TOWER (67): tid 0 kan bruges | objekt 15 er synligt<br>objekt 16 er synligt<br>objekt 17 er synligt<br>objekt 18 er synligt |  |
| S.EAST TOWER 65:29 brug | vej S.EAST TOWER (65) → MAGISTER (73) | S.EAST TOWER (65) → MAGISTER (73)<br>S.EAST TOWER (65) → MAGISTER (73) ved skyd 9<br>S.EAST TOWER (65): brug 28 kan bruges | S.EAST TOWER (65): brug 29 kan bruges | nøgle 6 er fundet | MAGISTER (73), CAPTIVE (74) |
| CAVERN 93:5 brug | pentacle (bit 13) |  | CAVERN (93): brug 5 kan bruges |  | PENTACLE VAULT (29), CAPTIVE (74) |
| CELLAR STEPS 31:7 brug | vej N.WEST TOWER (10) → CELLAR STEPS (31); vej CELLAR STEPS (31) → N.WEST TOWER (10) | CELLAR STEPS (31) → N.WEST TOWER (10)<br>CELLAR STEPS (31) → N.WEST TOWER (10) ved skyd 2<br>N.WEST TOWER (10) → CELLAR STEPS (31)<br>N.WEST TOWER (10) → CELLAR STEPS (31) ved skyd 19 | CELLAR STEPS (31): brug 6 kan bruges<br>CELLAR STEPS (31): brug 7 kan bruges |  |  |
| CAVERN 84:11 brug | pentacle (bit 12) |  | CAVERN (84): brug 11 kan bruges |  | PENTACLE VAULT (29), CAPTIVE (74) |
| CAVERN 96:3 brug | pentacle (bit 16) |  | CAVERN (96): brug 3 kan bruges |  | PENTACLE VAULT (29), CAPTIVE (74) |
| CAVERN 95:3 brug | pentacle (bit 15) |  | CAVERN (95): brug 3 kan bruges |  | PENTACLE VAULT (29), CAPTIVE (74) |
| VAULT VESTIBULE 28:10 brug | åbner døren til PENTACLE VAULT (28:3 → 29) | VAULT VESTIBULE (28) → PENTACLE VAULT (29)<br>VAULT VESTIBULE (28) → PENTACLE VAULT (29) ved skyd 3<br>VAULT VESTIBULE (28): brug 21 kan bruges | VAULT VESTIBULE (28): brug 10 kan bruges |  | PENTACLE VAULT (29), CAPTIVE (74) |
| N.WEST TOWER 10:25 brug | flytter ting i N.WEST TOWER (10) | N.WEST TOWER (10): brug 24 kan bruges | N.WEST TOWER (10) → VAULT VESTIBULE (28)<br>N.WEST TOWER (10) → VAULT VESTIBULE (28) ved skyd 3<br>N.WEST TOWER (10): brug 25 kan bruges |  |  |
| S.EAST TOWER 13:17 brug | flytter ting i S.EAST TOWER (13) |  | S.EAST TOWER (13) → COURTYARD (2)<br>S.EAST TOWER (13) → EAST PASSAGE (12)<br>S.EAST TOWER (13) → IGOR'S CHAMBER (22)<br>S.EAST TOWER (13) → IGOR'S CHAMBER (22) ved skyd 10<br>S.EAST TOWER (13) → KITCHEN (17)<br>S.EAST TOWER (13) → KITCHEN (17) ved skyd 9 og 7 til | objekt 16 er synligt<br>objekt 16 er ikke synligt |  |
| S.WEST TOWER 15:20 brug | flytter ting i GREAT HALL (6), S.WEST TOWER (15) | GREAT HALL (6): brug 31 kan bruges<br>GREAT HALL (6): brug 34 kan bruges<br>S.WEST TOWER (15): brug 13 kan bruges<br>S.WEST TOWER (15): brug 14 kan bruges<br>S.WEST TOWER (15): brug 16 kan bruges<br>S.WEST TOWER (15): brug 17 kan bruges | GREAT HALL (6) → S.WEST TOWER (15)<br>GREAT HALL (6) → S.WEST TOWER (15) ved skyd 1<br>S.WEST TOWER (15) → GREAT HALL (6)<br>S.WEST TOWER (15) → GREAT HALL (6) ved skyd 6<br>S.WEST TOWER (15): brug 18 kan bruges<br>S.WEST TOWER (15): brug 19 kan bruges og 4 til |  |  |
| N.WEST TOWER 53:19 brug | flytter ting i N.WEST TOWER (53) | N.WEST TOWER (53): brug 18 kan bruges<br>N.WEST TOWER (53): brug 21 kan bruges | N.WEST TOWER (53) → JUNK ROOM (61)<br>N.WEST TOWER (53) → JUNK ROOM (61) ved skyd 7<br>N.WEST TOWER (53): brug 19 kan bruges |  |  |
| N.WEST TOWER 53:21 brug | vej N.WEST TOWER (53) → JUNK ROOM (61) | N.WEST TOWER (53) → JUNK ROOM (61)<br>N.WEST TOWER (53) → JUNK ROOM (61) ved skyd 7<br>N.WEST TOWER (53): brug 19 kan bruges | N.WEST TOWER (53): brug 18 kan bruges<br>N.WEST TOWER (53): brug 21 kan bruges | objekt 18 er synligt |  |
| S.EAST TOWER 65:33 brug | vej STAIRWELL (24) → S.EAST TOWER (65); vej S.EAST TOWER (65) → STAIRWELL (24) | S.EAST TOWER (65) → STAIRWELL (24)<br>S.EAST TOWER (65) → STAIRWELL (24) ved skyd 2<br>S.EAST TOWER (65): brug 32 kan bruges<br>STAIRWELL (24) → S.EAST TOWER (65)<br>STAIRWELL (24) → S.EAST TOWER (65) ved skyd 6 | S.EAST TOWER (65): brug 33 kan bruges<br>STAIRWELL (24) → S.EAST TOWER (49) ved skyd 2<br>STAIRWELL (24) → STAIRWELL (11)<br>STAIRWELL (24): brug 25 kan bruges | nøgle 8 er fundet |  |
| MAGISTER 73:17 brug | vej MAGISTER (73) → CAPTIVE (74) | MAGISTER (73) → CAPTIVE (74)<br>MAGISTER (73): brug 16 kan bruges | MAGISTER (73): brug 17 kan bruges | nøgle 3 er fundet | CAPTIVE (74) |
| MAGISTER 73:14 skyd | Magister død, tronen væk; Magister ramt 43 gange; ånd nr. 27 | MAGISTER (73) → CAPTIVE (74)<br>MAGISTER (73) → S.EAST TOWER (65) | MAGISTER (73): skyd 14 kan bruges | antal dræbte ånder ≥ 25<br>var 10 ≤ 42<br>var 10 > 42 | CAPTIVE (74) |

## Handlinger uden betydning for vejen

Prøvet på samme måde; ingen udgang kom til eller forsvandt.

- COURTYARD 2:30 skyd: flytter ting i COURTYARD (2)
- COURTYARD 2:49 skyd: ånd nr. 1
- KITCHEN 17:29 brug: nøgle 9
- IGOR'S CHAMBER 22:29 brug: flytter ting i IGOR'S CHAMBER (22)
- IGOR'S CHAMBER 22:37 brug: nøgle 5
- IGOR'S CHAMBER 22:8 skyd: Igor ramt 5 gange; ånd nr. 2
- GREAT HALL 6:192 skyd: ånd nr. 3
- HAY BARN 3:3 skyd: ånd nr. 4
- STABLES 5:21 brug: flytter ting i STABLES (5)
- HOT BATHS 27:170 skyd: ånd nr. 5
- VAULT VESTIBULE 28:192 skyd: ånd nr. 6
- N.WEST TOWER 10:17 brug: flytter ting i N.WEST TOWER (10)
- HOSPITAL 14:192 skyd: ånd nr. 7
- STORES 62:192 skyd: ånd nr. 8
- NORTH PASSAGE 72:4 skyd: sætter noget i bevægelse
- N.EAST TOWER 67:10 brug: flytter ting i N.EAST TOWER (67)
- N.EAST TOWER 67:14 brug: flytter ting i N.EAST TOWER (67)
- N.WEST TOWER 76:170 skyd: ånd nr. 9
- SPIRITS' ABODE 78:188 skyd: ånd nr. 10
- SPIRITS' ABODE 78:170 skyd: ånd nr. 11
- SPIRITS' ABODE 78:192 skyd: ånd nr. 12
- WIZARD'S HUT 4:14 brug: nøgle 2
- ARMOURY 77:188 skyd: ånd nr. 13
- N.WEST TOWER 53:20 skyd: tæller i 53: 10
- N.WEST TOWER 53:24 skyd: flytter ting i N.WEST TOWER (53)
- N.EAST TOWER 51:11 brug: flytter ting i N.EAST TOWER (51)
- GRANARY 19:3 skyd: ånd nr. 14
- GRANARY 19:38 brug: flytter ting i GRANARY (19)
- GRANARY 19:48 brug: flytter ting i GRANARY (19)
- GRANARY 19:37 brug: flytter ting i GRANARY (19)
- GYMNASIUM 43:188 skyd: ånd nr. 15
- SHRINE 45:35 brug: nøgle 6
- INN 64:31 brug: flytter ting i INN (64)
- INN 64:30 brug: flytter ting i INN (64)
- WILDERNESS 1:52 brug: vej WILDERNESS (1) → CAVERN (96)
- DRAGON'S LAIR 21:10 skyd: flytter ting i DRAGON'S LAIR (21)
- DRAGON'S LAIR 21:11 skyd: flytter ting i DRAGON'S LAIR (21)
- DRAGON'S LAIR 21:12 skyd: flytter ting i DRAGON'S LAIR (21)
- DRAGON'S LAIR 21:13 skyd: flytter ting i DRAGON'S LAIR (21)
- DRAGON'S LAIR 21:17 skyd: flytter ting i DRAGON'S LAIR (21)
- DRAGON'S LAIR 21:18 skyd: flytter ting i DRAGON'S LAIR (21)
- DRAGON'S HOARD 58:28 brug: flytter ting i DRAGON'S HOARD (58)
- DRAGON'S LAIR 21:0 tid: ånd nr. 16
- KING'S SOLAR 18:6 brug: flytter ting i S.EAST TOWER (65)
- KING'S SOLAR 18:188 skyd: ånd nr. 17
- EAST PASSAGE 66:5 gå: vej EAST PASSAGE (66) → N.EAST TOWER (67)
- N.EAST TOWER 67:13 brug: flytter ting i N.EAST TOWER (67)
- N.EAST TOWER 67:12 brug: flytter ting i N.EAST TOWER (67)
- CELLAR CORRIDOR 98:7 gå: flytter ting i DUNGEON (101)
- DUNGEON 101:0 tid: flytter ting i DUNGEON (101)
- DUNGEON 101:27 skyd: ånd nr. 18
- CAVERN 93:188 skyd: ånd nr. 19
- CAVERN 84:188 skyd: ånd nr. 20
- CAVERN 96:188 skyd: ånd nr. 21
- CAVERN 95:188 skyd: ånd nr. 22
- CAVERN 94:5 brug: pentacle (bit 14)
- CAVERN 94:188 skyd: ånd nr. 23
- CURING ROOM 42:192 skyd: ånd nr. 24
- TORTURE CHAMBER 99:170 skyd: ånd nr. 25
- WINE CELLAR 100:170 skyd: ånd nr. 26
- PENTACLE VAULT 29:18 brug: nøgle 3
- N.WEST TOWER 10:28 brug: flytter ting i N.WEST TOWER (10)
- S.EAST TOWER 13:13 brug: flytter ting i S.EAST TOWER (13)
- STABLES 5:24 brug: flytter ting i STABLES (5)
- DISPLAY CHAMBER 60:19 brug: flytter ting i DISPLAY CHAMBER (60)
- SMITHY 7:27 brug: flytter ting i SMITHY (7)
- N.EAST TOWER 8:27 brug: flytter ting i N.EAST TOWER (8)

## Skjulte objekter

Alt, der er skjult eller ødelagt i et nyt spil, og hvem der kan vise det. *Afprøvet* betyder, at en søgning har ændret det.

| Objekt | Vises af | Afprøvet |
|---|---|---|
| WILDERNESS 1:16 | 1:28 skyd | ja |
| WILDERNESS 1:21 | 1:28 skyd | ja |
| WILDERNESS 1:22 | 1:28 skyd | ja |
| WILDERNESS 1:38 | 1:51 gå (hvis styrken ≥ 23) | ja |
| WILDERNESS 1:39 | 1:51 gå (hvis styrken ≥ 23) | ja |
| WILDERNESS 1:40 | 1:51 gå (hvis styrken ≥ 23) | ja |
| WILDERNESS 1:50 | ingen | nej |
| WILDERNESS 1:54 | 1:51 gå (hvis styrken ≥ 23) | ja |
| WILDERNESS 1:36 | 1:59 brug (hvis var 16 er 12) | nej |
| WILDERNESS 1:37 | 1:59 brug (hvis var 16 er 12) | nej |
| WILDERNESS 1:55 | 1:59 brug (hvis var 16 er 12) | nej |
| WILDERNESS 1:56 | 1:59 brug (hvis var 16 er 12) | nej |
| WILDERNESS 1:60 | ingen | nej |
| STAIRWELL 23:8 | 24:23 brug (hvis nøgle 5 er fundet); 49:13 brug (hvis nøgle 5 er fundet) | ja |
| STORES 62:3 | 62:36 brug | ja |
| STORES 62:27 | 62:36 brug | ja |
| STORES 62:28 | 62:36 brug | ja |
| STORES 62:29 | 62:36 brug | ja |
| STORES 62:30 | 62:36 brug | ja |
| STORES 62:31 | 62:36 brug | ja |
| STORES 62:32 | 62:36 brug | ja |
| STORES 62:34 | 62:36 brug | ja |
| STORES 62:35 | 62:36 brug | ja |
| STORES 62:125 | 62:36 brug | nej |
| PRIEST HOLE 63:15 | 63:gruppe 16 gå | nej |
| PRIEST HOLE 63:17 | 63:gruppe 16 gå | nej |
| PRIEST HOLE 63:22 | 63:gruppe 23 gå | nej |
| WASHROOM 47:43 | 47:7 brug | nej |
| WASHROOM 47:44 | 47:7 brug | nej |
| GARDEROBE 48:17 | 48:11 brug | nej |
| GARDEROBE 48:18 | 48:11 brug | nej |
| GARDEROBE 48:19 | 48:11 brug | nej |
| GARDEROBE 48:20 | 48:11 brug | nej |
| GARDEROBE 48:21 | 48:11 brug | nej |
| GARDEROBE 48:22 | 48:11 brug | nej |
| GARDEROBE 48:23 | 48:12 brug (hvis objekt 24 er synligt); 48:12 brug (hvis objekt 23 er synligt); 48:14 brug | nej |
| GARDEROBE 48:24 | 48:12 brug (hvis objekt 25 er synligt); 48:12 brug (hvis objekt 24 er synligt); 48:23 brug | nej |
| GARDEROBE 48:25 | 48:12 brug (hvis objekt 26 er synligt); 48:12 brug (hvis objekt 25 er synligt); 48:24 brug | nej |
| GARDEROBE 48:26 | 48:12 brug (hvis objekt 27 er synligt); 48:12 brug (hvis objekt 26 er synligt); 48:25 brug | nej |
| GARDEROBE 48:27 | 48:12 brug (hvis objekt 28 er synligt); 48:12 brug (hvis objekt 27 er synligt); 48:26 brug | nej |
| GARDEROBE 48:28 | 48:12 brug (hvis objekt 28 er synligt); 48:27 brug | nej |
| CATACOMBS 89:8 | 89:7 gå; 89:7 brug (hvis styrken ≥ 19) | nej |
| DRAGON'S HOARD 58:27 | 58:28 brug; 58:28 skyd | ja |
| DRAGON'S HOARD 58:29 | 58:9 brug | ja |
| STAIRWELL 11:15 | ingen | nej |
| STAIRWELL 11:17 | 11:22 brug (hvis nøgle 10 er fundet); 13:30 brug (hvis nøgle 10 er fundet) | ja |
| SHRINE 45:2 | 45:9 gå; 44:41 gå | nej |
| CELLAR CORRIDOR 98:24 | 98:8 brug (hvis objekt 24 er ikke synligt, var 14 ≤ 6) | nej |
| TORTURE CHAMBER 99:9 | 99:7 brug | nej |
| TORTURE CHAMBER 99:10 | 99:7 brug | nej |
| TORTURE CHAMBER 99:11 | 99:7 brug | nej |
| TORTURE CHAMBER 99:50 | 99:31 brug | nej |
| TORTURE CHAMBER 99:51 | 99:31 brug | nej |
| BELLTOWER 102:13 | 102:12 brug | nej |
| BELLTOWER 102:14 | 102:12 brug | nej |
| BELLTOWER 102:16 | 102:12 brug | ja |
| STAIRCASE 80:3 | 80:11 brug | ja |
| STAIRCASE 80:12 | 80:11 brug | ja |
| STAIRCASE 80:13 | 80:11 brug | ja |
| STAIRCASE 80:14 | 80:11 brug | ja |
| VAULT VESTIBULE 28:21 | 28:21 brug; 28:10 brug | ja |
| VAULT VESTIBULE 28:31 | 28:betingelse 5 gå (hvis pentacle-bit 22 er ikke sat) | ja |
| VAULT VESTIBULE 28:32 | 28:betingelse 6 gå (hvis pentacle-bit 23 er ikke sat) | ja |
| VAULT VESTIBULE 28:33 | 28:betingelse 7 gå (hvis pentacle-bit 24 er ikke sat) | ja |
| VAULT VESTIBULE 28:34 | 28:betingelse 8 gå (hvis pentacle-bit 25 er ikke sat) | ja |
| VAULT VESTIBULE 28:35 | 28:betingelse 9 gå (hvis pentacle-bit 26 er ikke sat) | nej |
| VAULT VESTIBULE 28:5 | 28:betingelse 0 gå (hvis pentacle-bit 12 er ikke sat) | ja |
| VAULT VESTIBULE 28:6 | 28:betingelse 1 gå (hvis pentacle-bit 13 er ikke sat) | ja |
| VAULT VESTIBULE 28:7 | 28:betingelse 2 gå (hvis pentacle-bit 14 er ikke sat) | ja |
| VAULT VESTIBULE 28:8 | 28:betingelse 3 gå (hvis pentacle-bit 15 er ikke sat) | ja |
| VAULT VESTIBULE 28:9 | 28:betingelse 4 gå (hvis pentacle-bit 16 er ikke sat) | ja |
| VAULT VESTIBULE 28:10 | 28:betingelse 11 gå (hvis objekt 30 er synligt, pentacle-bit 12 er sat, pentacle-bit 13 er sat, pentacle-bit 14 er sat, pentacle-bit 15 er sat, pentacle-bit 16 er sat, pentacle-bit 22 er sat, pentacle-bit 23 er sat, pentacle-bit 24 er sat, pentacle-bit 25 er sat, pentacle-bit 26 er sat); 28:21 brug; 28:10 brug | ja |
| STAIRCASE 81:3 | 81:14 brug (hvis nøgle 5 er fundet); 82:16 brug (hvis nøgle 5 er fundet) | ja |
| STAIRCASE 81:13 | 81:14 brug (hvis nøgle 5 er fundet); 82:16 brug (hvis nøgle 5 er fundet) | ja |
| STAIRCASE 81:15 | 81:14 brug (hvis nøgle 5 er fundet); 82:16 brug (hvis nøgle 5 er fundet) | ja |
| STAIRCASE 82:2 | 81:14 brug (hvis nøgle 5 er fundet); 82:16 brug (hvis nøgle 5 er fundet) | ja |
| BARRACKS 75:2 | 75:40 brug (hvis nøgle 7 er fundet); 67:21 brug (hvis nøgle 7 er fundet) | nej |
| KING'S SOLAR 18:5 | 18:6 brug | nej |
| STAIRWELL 24:2 | 24:23 brug (hvis nøgle 5 er fundet); 49:13 brug (hvis nøgle 5 er fundet) | ja |
| EAST PASSAGE 66:3 | 66:5 gå | ja |
| WIZARD'S HUT 4:20 | 4:7 brug | ja |
| WIZARD'S HUT 4:21 | 2:56 brug | ja |
| GREAT HALL 6:1 | 6:31 brug; 15:13 brug | ja |
| S.WEST TOWER 15:18 | 6:31 brug; 15:13 brug | ja |
| S.WEST TOWER 15:19 | 6:31 brug; 15:13 brug | ja |
| S.WEST TOWER 15:20 | 6:31 brug; 15:13 brug | ja |
| S.WEST TOWER 15:21 | 6:31 brug; 15:13 brug | ja |
| S.WEST TOWER 15:22 | 6:31 brug; 15:13 brug | ja |
| S.WEST TOWER 15:23 | 6:31 brug; 15:13 brug | ja |
| N.WEST TOWER 53:6 | 53:16 brug (hvis objekt 24 er ikke synligt); 60:34 brug (hvis 53:24 er ikke synligt) | ja |
| N.WEST TOWER 53:17 | 53:16 brug (hvis objekt 24 er ikke synligt); 60:34 brug (hvis 53:24 er ikke synligt) | ja |
| N.WEST TOWER 53:19 | 53:18 brug (hvis objekt 21 er synligt); 53:21 brug (hvis objekt 18 er synligt) | ja |
| N.WEST TOWER 53:21 | 53:20 skyd (hvis var 3 er 10) | ja |
| N.EAST TOWER 8:19 | 8:22 brug; 27:26 brug | ja |
| N.EAST TOWER 8:23 | 8:22 brug; 27:26 brug | ja |
| DISPLAY CHAMBER 60:2 | 53:16 brug (hvis objekt 24 er ikke synligt); 60:34 brug (hvis 53:24 er ikke synligt) | ja |
| DISPLAY CHAMBER 60:9 | ingen | nej |
| STABLES 5:22 | 5:21 brug; 5:22 brug | ja |
| SMITHY 7:24 | 7:13 brug | nej |
| SMITHY 7:25 | 7:13 brug | nej |
| SMITHY 7:26 | 7:13 brug | nej |
| MAGISTER 73:3 | 73:17 brug (hvis nøgle 3 er fundet) | ja |
| MAGISTER 73:34 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er ikke 2) | ja |
| MAGISTER 73:35 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er ikke 2) | ja |
| MAGISTER 73:36 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er ikke 2) | ja |
| MAGISTER 73:37 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er ikke 2) | ja |
| MAGISTER 73:38 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er ikke 2) | ja |
| MAGISTER 73:39 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er ikke 2) | ja |
| MAGISTER 73:40 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er ikke 2) | ja |
| MAGISTER 73:41 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er ikke 2) | ja |
| MAGISTER 73:42 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er ikke 2) | ja |
| MAGISTER 73:43 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er ikke 2) | ja |
| MAGISTER 73:44 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er ikke 2) | ja |
| MAGISTER 73:45 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er 2) | ja |
| MAGISTER 73:46 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er 2) | ja |
| MAGISTER 73:47 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er 2) | ja |
| MAGISTER 73:48 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er 2) | ja |
| MAGISTER 73:49 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er 2) | ja |
| MAGISTER 73:50 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er 2) | ja |
| MAGISTER 73:51 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er 2) | ja |
| MAGISTER 73:52 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er 2) | ja |
| MAGISTER 73:53 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er 2) | ja |
| MAGISTER 73:54 | 73:betingelse 0 gå (hvis var 1 er ikke 0, var 1 er 2) | ja |
| MAGISTER 73:16 | 73:17 brug (hvis nøgle 3 er fundet) | ja |
| MAGISTER 73:18 | 73:17 brug (hvis nøgle 3 er fundet) | ja |
| MAGISTER 73:20 | 73:14 skyd (hvis antal dræbte ånder ≥ 25, var 10 ≤ 42) | nej |
| DRAGON'S LAIR 21:19 | ingen | nej |
| DRAGON'S LAIR 21:24 | ingen | nej |
| DRAGON'S LAIR 21:25 | ingen | nej |
| DRAGON'S LAIR 21:30 | 21:17 skyd | ja |
| DRAGON'S LAIR 21:31 | 21:18 skyd | ja |
| CELLAR STEPS 31:2 | 31:7 brug | ja |
| CELLAR STEPS 31:5 | 31:7 brug | ja |
| CELLAR STEPS 31:8 | 31:7 brug | ja |
| CELLAR STEPS 31:9 | 31:7 brug | ja |
| COURTYARD 2:49 | 2:30 skyd | ja |
| COURTYARD 2:51 | 2:30 skyd | nej |
| N.WEST TOWER 10:3 | 10:24 brug | ja |
| N.WEST TOWER 10:9 | 10:18 brug (hvis objekt 22 er ikke synligt) | ja |
| N.WEST TOWER 10:19 | 31:7 brug | ja |
| N.WEST TOWER 10:14 | 10:16 brug | ja |
| N.WEST TOWER 10:15 | 10:17 brug | ja |
| N.WEST TOWER 10:23 | 10:18 brug (hvis objekt 22 er ikke synligt) | ja |
| N.WEST TOWER 10:25 | 10:24 brug | ja |
| N.WEST TOWER 10:32 | 10:gruppe 13 gå | ja |
| S.EAST TOWER 13:5 | 11:22 brug (hvis nøgle 10 er fundet); 13:30 brug (hvis nøgle 10 er fundet) | ja |
| S.EAST TOWER 13:9 | 13:32 brug | ja |
| S.EAST TOWER 13:10 | 13:23 brug (hvis nøgle 9 er fundet) | ja |
| S.EAST TOWER 13:18 | 13:17 brug | nej |
| S.EAST TOWER 13:21 | 13:20 brug | nej |
| S.EAST TOWER 13:24 | 13:23 brug (hvis nøgle 9 er fundet) | ja |
| S.EAST TOWER 13:25 | 13:23 brug (hvis nøgle 9 er fundet) | ja |
| S.EAST TOWER 13:26 | 13:17 brug (hvis objekt 16 er ikke synligt); 13:20 brug (hvis objekt 16 er ikke synligt); 13:gruppe 19 gå | ja |
| S.EAST TOWER 13:29 | 11:22 brug (hvis nøgle 10 er fundet); 13:30 brug (hvis nøgle 10 er fundet) | ja |
| S.EAST TOWER 13:31 | 11:22 brug (hvis nøgle 10 er fundet); 13:30 brug (hvis nøgle 10 er fundet) | ja |
| S.EAST TOWER 13:33 | 13:32 brug | ja |
| GRANARY 19:7 | 19:gruppe 6 gå | nej |
| GRANARY 19:8 | 19:gruppe 6 gå | nej |
| GRANARY 19:9 | 19:gruppe 6 gå | nej |
| GRANARY 19:16 | 19:45 brug | ja |
| GRANARY 19:17 | 19:45 brug | ja |
| GRANARY 19:18 | 19:45 brug | ja |
| GRANARY 19:19 | 19:45 brug | ja |
| GRANARY 19:20 | 19:45 brug | ja |
| GRANARY 19:21 | 19:27 brug (hvis objekt 21 er ikke synligt, nøgle 1 er fundet) | ja |
| GRANARY 19:22 | 19:27 brug (hvis objekt 21 er ikke synligt, nøgle 1 er fundet) | ja |
| GRANARY 19:23 | 19:26 brug (hvis bit 20 er sat, kravletilstanden < 0); 19:26 brug (hvis bit 20 er ikke sat); 19:37 brug | ja |
| GRANARY 19:24 | 19:26 brug (hvis bit 20 er sat, kravletilstanden < 0); 19:26 brug (hvis bit 20 er ikke sat); 19:37 brug | ja |
| GRANARY 19:25 | 19:26 brug (hvis bit 20 er sat, kravletilstanden < 0); 19:26 brug (hvis bit 20 er ikke sat); 19:37 brug | ja |
| GRANARY 19:26 | 19:27 brug (hvis objekt 21 er ikke synligt, nøgle 1 er fundet) | ja |
| GRANARY 19:27 | 19:45 brug | ja |
| GRANARY 19:28 | 19:45 brug | ja |
| GRANARY 19:29 | 19:39 brug; 19:45 brug | ja |
| GRANARY 19:30 | 19:39 brug; 19:45 brug | ja |
| GRANARY 19:31 | 19:39 brug; 19:45 brug | ja |
| GRANARY 19:32 | 19:39 brug; 19:45 brug | ja |
| GRANARY 19:37 | 19:46 brug; 19:48 brug | ja |
| GRANARY 19:39 | 19:29 brug | nej |
| GRANARY 19:40 | 19:39 brug; 19:45 brug | ja |
| GRANARY 19:41 | 19:46 brug; 19:48 brug | ja |
| GRANARY 19:42 | 19:37 brug; 19:40 brug | ja |
| GRANARY 19:43 | 19:37 brug; 19:40 brug | ja |
| GRANARY 19:44 | 19:37 brug; 19:40 brug | ja |
| GRANARY 19:45 | 19:37 brug; 19:40 brug | ja |
| GRANARY 19:46 | 19:37 brug; 19:40 brug | ja |
| GRANARY 19:48 | 19:38 brug; 19:41 brug | ja |
| GRANARY 19:49 | 19:38 brug; 19:41 brug | ja |
| IGOR'S CHAMBER 22:3 | 22:29 brug (hvis objekt 7 er synligt) | ja |
| IGOR'S CHAMBER 22:31 | 22:29 brug; 22:29 brug (hvis objekt 7 er synligt) | ja |
| IGOR'S CHAMBER 22:32 | 22:29 brug; 22:29 brug (hvis objekt 7 er synligt) | ja |
| IGOR'S CHAMBER 22:33 | 22:29 brug (hvis objekt 7 er synligt) | ja |
| IGOR'S CHAMBER 22:34 | 22:29 brug (hvis objekt 7 er synligt) | ja |
| IGOR'S CHAMBER 22:35 | 22:29 brug (hvis objekt 7 er synligt) | ja |
| IGOR'S CHAMBER 22:36 | 22:29 brug (hvis objekt 7 er synligt) | ja |
| IGOR'S CHAMBER 22:37 | 22:29 brug (hvis objekt 7 er synligt) | ja |
| IGOR'S CHAMBER 22:38 | 22:29 brug (hvis objekt 7 er synligt) | ja |
| IGOR'S CHAMBER 22:39 | 22:29 brug (hvis objekt 7 er synligt) | ja |
| IGOR'S CHAMBER 22:40 | 22:29 brug (hvis objekt 7 er synligt) | ja |
| IGOR'S CHAMBER 22:44 | 22:8 skyd | nej |
| IGOR'S CHAMBER 22:45 | 22:8 skyd | nej |
| IGOR'S CHAMBER 22:46 | 22:8 skyd | nej |
| IGOR'S CHAMBER 22:47 | 22:8 skyd | nej |
| IGOR'S CHAMBER 22:5 | 22:29 brug (hvis objekt 7 er synligt) | ja |
| IGOR'S CHAMBER 22:6 | 22:29 brug (hvis objekt 7 er synligt) | ja |
| HOT BATHS 27:2 | 8:22 brug; 27:26 brug | ja |
| HOT BATHS 27:4 | 80:11 brug | ja |
| HOT BATHS 27:12 | 27:gruppe 22 gå | ja |
| HOT BATHS 27:13 | 27:gruppe 22 gå | ja |
| HOT BATHS 27:14 | 27:gruppe 22 gå | ja |
| HOT BATHS 27:15 | 27:gruppe 22 gå | ja |
| HOT BATHS 27:16 | 27:gruppe 22 gå | ja |
| HOT BATHS 27:23 | 27:gruppe 22 gå | ja |
| HOT BATHS 27:27 | 27:gruppe 21 gå | ja |
| S.EAST TOWER 33:7 | 33:11 brug (hvis styrken ≥ 19) | ja |
| S.EAST TOWER 33:9 | 33:15 brug (hvis objekt 18 er ikke synligt) | nej |
| S.EAST TOWER 33:14 | 33:11 brug (hvis styrken ≥ 19) | ja |
| S.EAST TOWER 33:16 | 33:15 brug (hvis objekt 18 er ikke synligt) | nej |
| N.WEST TOWER 37:5 | 37:24 brug | ja |
| N.WEST TOWER 37:9 | 37:13 brug (hvis nøgle 4 er fundet) | ja |
| N.WEST TOWER 37:12 | 37:13 brug (hvis nøgle 4 er fundet) | ja |
| N.WEST TOWER 37:14 | 37:13 brug (hvis nøgle 4 er fundet) | ja |
| N.WEST TOWER 37:19 | 37:16 brug | ja |
| N.WEST TOWER 37:25 | 37:24 brug | ja |
| N.WEST TOWER 37:27 | 37:gruppe 18 gå | ja |
| LIBRARY 44:3 | 45:9 gå; 44:41 gå | nej |
| LIBRARY 44:41 | 44:25 brug | ja |
| LIBRARY 44:42 | 44:25 brug | ja |
| LIBRARY 44:43 | 44:25 brug | ja |
| LIBRARY 44:44 | 44:25 brug | ja |
| LIBRARY 44:45 | 44:25 brug | ja |
| LIBRARY 44:46 | 45:9 gå; 44:25 brug; 44:41 gå | ja |
| POTTERY 46:9 | 46:8 brug | nej |
| POTTERY 46:10 | 46:8 brug | nej |
| POTTERY 46:11 | 46:8 brug | nej |
| POTTERY 46:12 | 46:8 brug | nej |
| POTTERY 46:41 | 46:19 brug | nej |
| POTTERY 46:42 | 46:19 brug | nej |
| POTTERY 46:43 | 46:19 brug | nej |
| S.EAST TOWER 49:2 | 24:23 brug (hvis nøgle 5 er fundet); 49:13 brug (hvis nøgle 5 er fundet) | ja |
| S.EAST TOWER 49:14 | 24:23 brug (hvis nøgle 5 er fundet); 49:13 brug (hvis nøgle 5 er fundet) | ja |
| S.EAST TOWER 49:12 | 24:23 brug (hvis nøgle 5 er fundet); 49:13 brug (hvis nøgle 5 er fundet) | ja |
| S.EAST TOWER 49:17 | 49:16 brug | ja |
| N.EAST TOWER 51:13 | 51:10 brug | ja |
| N.EAST TOWER 51:14 | 51:11 brug | ja |
| N.EAST TOWER 51:19 | 51:gruppe 18 gå | ja |
| N.EAST TOWER 51:20 | 51:gruppe 12 gå | ja |
| S.EAST TOWER 65:2 | 24:25 brug (hvis nøgle 8 er fundet); 65:33 brug (hvis nøgle 8 er fundet) | ja |
| S.EAST TOWER 65:7 | 65:13 brug (hvis nøgle 2 er fundet) | ja |
| S.EAST TOWER 65:9 | 65:29 brug (hvis nøgle 6 er fundet) | ja |
| S.EAST TOWER 65:12 | 65:13 brug (hvis nøgle 2 er fundet) | ja |
| S.EAST TOWER 65:14 | 65:13 brug (hvis nøgle 2 er fundet) | ja |
| S.EAST TOWER 65:17 | 18:6 brug | ja |
| S.EAST TOWER 65:21 | 65:gruppe 25 gå | ja |
| S.EAST TOWER 65:23 | 65:gruppe 25 gå | ja |
| S.EAST TOWER 65:28 | 65:29 brug (hvis nøgle 6 er fundet) | ja |
| S.EAST TOWER 65:30 | 65:29 brug (hvis nøgle 6 er fundet) | ja |
| S.EAST TOWER 65:32 | 24:25 brug (hvis nøgle 8 er fundet); 65:33 brug (hvis nøgle 8 er fundet) | ja |
| S.EAST TOWER 65:34 | 24:25 brug (hvis nøgle 8 er fundet); 65:33 brug (hvis nøgle 8 er fundet) | ja |
| S.EAST TOWER 65:42 | 65:gruppe 25 gå | ja |
| S.EAST TOWER 65:43 | 65:gruppe 25 gå | ja |
| N.EAST TOWER 67:5 | 75:40 brug (hvis nøgle 7 er fundet); 67:21 brug (hvis nøgle 7 er fundet) | nej |
| N.EAST TOWER 67:15 | 67:10 brug | ja |
| N.EAST TOWER 67:16 | 67:12 brug | ja |
| N.EAST TOWER 67:17 | 67:13 brug | ja |
| N.EAST TOWER 67:18 | 67:14 brug | ja |
| N.EAST TOWER 67:20 | 75:40 brug (hvis nøgle 7 er fundet); 67:21 brug (hvis nøgle 7 er fundet) | nej |
| N.EAST TOWER 67:22 | 75:40 brug (hvis nøgle 7 er fundet); 67:21 brug (hvis nøgle 7 er fundet) | nej |
| N.EAST TOWER 67:23 | 67:gruppe 9 gå | ja |
| DUNGEON 101:12 | 101:gruppe 28 gå | nej |

## Blindgyder

- OUBLIETTE (97), via 8:21, 11:11 og 89:6: ingen udgang i data.
- Fængselsarealerne 84, 93, 94, 95 og 96 nås ved fald, der koster 2 i styrke. Vejen op igen går gennem 31, og 31:7 åbner den faste vej 31 → 10.
- Klokken: måleren når 64 efter 62 minutter uden dræbte ånder. Hver dræbt ånd sænker den, så ruterne har god tid.
- Tre pentacles kan kun nås ved at falde ned fra et bestemt sted: 96:3 fra 1:54, 95:3 fra 83:14 og prinsens 94:5 fra 27:23, når badet 27:20 er tømt. Fra gangene er de spærret (normalt og fint net). 1:54 åbnes af stenen 1:51–1:53, som kræver styrke 23. Er styrken lavere, skal der spises først.
- Areal 74 er slutningen. Der er ingen vej tilbage, og ingen er nødvendig.

## Metode og forbehold

- Et ja er sikkert: ruterne er afspillet fra et nyt spil med ruteprogrammets input (løb, kig, brug, kast), med uret i gang og uden at flytte spilleren på anden måde.
- Tiden er regnet med løb uden pauser og med drejninger, der ikke tager tid. Et menneske bruger mere.
- Et nej fra data (afsnittet "Hvad der ikke kan undværes") regner med, at alt, der kan ske, sker. Det bruger to ting, der ikke står i scripts: at 73:3 er spærret, mens tronen 73:9 står, og at et objekt, hvor faste terninger fylder alle celler rundt om det, hjørnerne med, ikke kan røres eller rammes.
- En dør med en terning foran er ikke altid lukket: spilleren har en radius på 10/64 celle, og kanten af døren ved siden af terningen tæller som berøring. Sådan kommer man fra 53 til 61 (dør 53:7) uden at sprænge 53:18. Det følger af bevægelseskoden og er afspillet med input, men ikke prøvet i det originale DOS-spil. Døren 15:13 giver efter på samme måde i hjørnet, også med de oprindelige skridt og drejninger på 5 grader. Med drejninger på 10 grader blev det ikke set i en kort søgning.
- Beviset fra data regner ikke med scripts, der kører ved indgangen til et areal, og kan derfor ikke se, at pentacle 14 er bundet til helten. Det er vist af søgningen.
- At 73:3 er spærret, er et søgeresultat: normalt net, fint net og net på én enhed nåede alle højst x = 95,9, og muren står ved 96. Alle tre søgninger blev færdige. Det gælder kun, fordi reglerne er rettet: en uafhængig søgning med tilfældige bevægelser gik først gennem muren ved tronen og gennem muren foran 28:3 og vandt uden at dræbe Magister. Går man næsten parallelt med en mur, kan man ende én enhed for dybt, og så regner bevægelseskoden muren for at ligge bag spilleren. ScummVM's kode gør det samme. `CellMovement::keep_out` stopper det nu; det er altså en bevidst afvigelse fra ScummVM. Efter rettelsen kom samme søgning ikke igennem de to steder.
- Rettelsen dækker bevægelser på ét gulv. Med lange dele på 0,1 s (kun mulige ved virkelige hovedbevægelser i VR) eller med de oprindelige skridt i løb næsten langs en akse kan spilleren stadig blive kastet ud af rummet i et fald. Med spillets faste trin på 0,02 s er det ikke set.
- Et forbud mod en handling gælder også de objekter i samme areal, der kører samme script med EXECUTE, fx 45:35 til 45:38. Ellers ville en anden del af samme genstand se ud som en anden vej.
- 'Ikke afgjort' er ikke et nej. En uafhængig søgning med tilfældige bevægelser og fri retning nåede flere af de handlinger, der står som ikke nået. Fra prinsens rute lige før 15:14 vandt den uden 15:14, med alle 27 ånder. Den brugte fuld styrke, og 1:59 var forbudt. Uden 13:23, 13:30, 13:32, 17:29 og 33:11 stoppede den efter 8 til 20 minutter uden at vinde. De øvrige blev ikke prøvet på den måde. Kun 'nej (bevist af data)' er et nej.
- 'Ja, med noget af' nævner de ekstra handlinger, søgningen gjorde. De er ikke alle nødvendige.
- Søgningen er begrænset af nettet: ét sted beholdes pr. rum på 8 verdensenheder, eller en celle, hvor den er større (en celle er 32/skala enheder), med 8 retninger. Fint net: 3 enheder eller en halv celle, med 16 retninger. Smalle åbninger kan være overset. JUNK ROOM (61) krævede fint net. Den sidste kontrol af hvert nej brugte også fint net i 15, 19, 20, 23, 24, 53 og 103.
- Kravling er kun søgt overalt i de frie søgninger. I søgninger efter bestemte handlinger er den kun med i arealerne 17, 19, 27, 45, 61 og 83.
- En handling kan være taget ud, fordi en anden på vejen gør det samme: 1:52 er taget ud, fordi det at gå ind i stenen 1:51 kører samme script.
- Tabellerne over andre måder er regnet uden ur og med fuld styrke. De siger, hvad låsene tillader, ikke at hver variant er afspillet i tide.
- Et eksempel på forskellen: prinsens tabel siger, at skuddet på vindebroen (1:28) kan undværes, fordi stenen 1:51 åbner et fald til fangehullet og vejen 31 → 10. Stenen kræver styrke 23 (`1:51 C: IFGTEQ(29,23)`). Uden for borgen er 4:3 den eneste mad, søgningen kan nå, og den giver kun 19. I praksis skal vindebroen altså ned, når 1:59 ikke bruges. Begge helte er prøvet.
- Styrke er sat til fuld (24) i søgningen. Ruterne selv er afspillet med rigtig styrke.
- Åbner og lukker er målt fra de indgange, som scripts fører til, i den tilstand, søgningen var nået til. En anden rækkefølge kan give andre linjer.
- Tabellen over blokader er målt for prinsen. Prinsessen er kun undersøgt i ruten, i beviset fra data og i tabellen over delmål.
- Bit 21 og spøgelsernes dele skifter hele tiden og er ikke en del af tilstanden. Spøgelser kan stå et andet sted end i søgningen; ruteprogrammet sigter igen, når det er fremme.
- REDRAW og DELAY tager ingen tid i regelmodellen.
- Kontrol med fint net: 596 søgninger (areal × indgang × tilstand). Arealer, hvor det fine net ramte loftet: BALLROOM (59). Forskelle:
  - nyt spil: kun fint net: WILDERNESS (1) → GATEHOUSE (20)
  - nyt spil: kun fint net: S.WEST TOWER (15) → GREAT HALL (6)
  - nyt spil: kun fint net: GATEHOUSE (20) → WILDERNESS (1)
  - nyt spil: kun normalt net: GATEHOUSE (20) → WILDERNESS (1)
  - nyt spil: kun fint net: STAIRWELL (24) → S.EAST TOWER (65)
  - nyt spil: kun fint net: N.WEST TOWER (53) → JUNK ROOM (61)
  - nyt spil: kun fint net: DISPLAY CHAMBER (60): brug 22 kan bruges
  - nyt spil: kun fint net: DISPLAY CHAMBER (60): brug 24 kan bruges
  - før sidste trin af ruten: kun fint net: WILDERNESS (1) → GATEHOUSE (20)
  - før sidste trin af ruten: kun fint net: GRANARY (19) → DISPLAY CHAMBER (60) ved tid 0
  - før sidste trin af ruten: kun fint net: GRANARY (19) → DISPLAY CHAMBER (60) ved brug 29
  - før sidste trin af ruten: kun fint net: GRANARY (19) → DISPLAY CHAMBER (60) ved brug 30
  - før sidste trin af ruten: kun fint net: GRANARY (19) → DISPLAY CHAMBER (60) ved brug 31
  - før sidste trin af ruten: kun fint net: GRANARY (19) → DISPLAY CHAMBER (60) ved brug 32
  - før sidste trin af ruten: kun fint net: GRANARY (19) → DISPLAY CHAMBER (60) ved brug 40
  - før sidste trin af ruten: kun fint net: GATEHOUSE (20) → WILDERNESS (1)
  - før sidste trin af ruten: kun normalt net: GATEHOUSE (20) → WILDERNESS (1)
  - før sidste trin af ruten: kun fint net: STAIRWELL (23) → S.EAST TOWER (49) ved skyd 8
  - før sidste trin af ruten: kun fint net: DISPLAY CHAMBER (60): brug 22 kan bruges
  - før sidste trin af ruten: kun fint net: DISPLAY CHAMBER (60): brug 24 kan bruges
  - før sidste trin af ruten: kun fint net: BELOW STAIRCASE (103) → STAIRCASE (81) ved skyd 12
- Dækkede veje: 1 rektangler er helt dækket af terninger ved start. Fra 26838 pladser kunne markøren ramme disse gennem dækket: ingen.

## Trin for trin

### Prinsen

| Tid | Delmål | Vej | Styrke | Ånder |
|---|---|---|---|---|
| 0:00 | flytter ting i WILDERNESS (1), GATEHOUSE (20) (1:28 skyd) | 1 | 16 | 0 |
| 0:04 | nøgle 1 (2:56 brug) | 1 → 2 | 16 | 0 |
| 0:04 | flytter ting i COURTYARD (2) (2:30 skyd) | 2 | 16 | 0 |
| 0:04 | ånd nr. 1 (2:49 skyd) | 2 | 16 | 1 |
| 0:07 | flytter ting i BELLTOWER (102) (102:12 brug) | 2 → 83 → 102 | 16 | 1 |
| 0:07 | pentacle (bit 26) (102:16 brug) | 102 | 16 | 1 |
| 0:12 | vej S.EAST TOWER (13) → KITCHEN (17) (13:32 brug) | 102 → 83 → 2 → 13 | 16 | 1 |
| 0:13 | nøgle 9 (17:29 brug) | 13 → 17 | 16 | 1 |
| 0:14 | vej S.EAST TOWER (13) → IGOR'S CHAMBER (22) (13:23 brug) | 17 → 13 | 16 | 1 |
| 0:14 | flytter ting i IGOR'S CHAMBER (22) (22:29 brug) | 13 → 22 | 16 | 1 |
| 0:15 | nøgle 5 (22:37 brug) | 22 | 16 | 1 |
| 0:15 | Igor ramt 5 gange; ånd nr. 2 ×5 (22:8 skyd) | 22 | 16 | 2 |
| 0:21 | vej GREAT HALL (6) → S.WEST TOWER (15) (15:14 brug) | 22 → 13 → 2 → 20 → 25 → 15 | 16 | 2 |
| 0:21 | ånd nr. 3 (6:192 skyd) | 15 → 6 | 16 | 3 |
| 0:29 | nøgle 8 (3:34 brug) | 6 → 15 → 25 → 20 → 26 → 13 → 2 → 3 | 16 | 3 |
| 0:29 | ånd nr. 4 (3:3 skyd) | 3 | 16 | 4 |
| 0:30 | flytter ting i STABLES (5) (5:21 brug) | 3 → 2 → 5 | 16 | 4 |
| 0:32 | nøgle 4 (2:11 brug) | 5 → 2 | 16 | 4 |
| 0:36 | vej N.EAST TOWER (8) → HOT BATHS (27); vej HOT BATHS (27) → N.EAST TOWER (8) (8:22 brug) | 2 → 8 | 16 | 4 |
| 0:36 | ånd nr. 5 (27:170 skyd) | 8 → 27 | 16 | 5 |
| 0:39 | vej HOT BATHS (27) → CAVERN (94) (27:20 brug) | 27 | 16 | 5 |
| 0:46 | vej N.WEST TOWER (10) → VAULT VESTIBULE (28) (10:24 brug) | 27 → 8 → 9 → 10 | 16 | 5 |
| 0:46 | nøgle 10 (28:11 brug) | 10 → 28 | 16 | 5 |
| 0:46 | ånd nr. 6 (28:192 skyd) | 28 | 16 | 6 |
| 0:48 | flytter ting i N.WEST TOWER (10) (10:22 skyd) | 28 → 10 | 16 | 6 |
| 0:48 | flytter ting i N.WEST TOWER (10) (10:17 brug) | 10 | 16 | 6 |
| 0:49 | vej N.WEST TOWER (10) → GUARD ROOM (30) (10:18 brug) | 10 | 16 | 6 |
| 0:53 | flytter ting i N.WEST TOWER (10) (10:16 brug) | 10 | 16 | 6 |
| 1:04 | vej STAIRWELL (11) → S.EAST TOWER (13); vej S.EAST TOWER (13) → STAIRWELL (11) (13:30 brug) | 10 → 9 → 8 → 2 → 13 | 16 | 6 |
| 1:05 | flytter ting i S.EAST TOWER (13) (13:13 brug) | 13 | 19 | 6 |
| 1:17 | vej S.EAST TOWER (33) → POTTERY (46) (33:11 brug) | 13 → 2 → 8 → 12 → 13 → 11 → 23 → 33 | 19 | 6 |
| 1:18 | stenrejse slået til (46:37 brug) | 33 → 46 | 19 | 6 |
| 1:19 | ånd nr. 7 (14:192 skyd) | 46 → 33 → 34 → 35 → 14 | 19 | 7 |
| 1:19 | vej STAIRCASE (81) → STAIRCASE (82); vej STAIRCASE (82) → STAIRCASE (81) (81:14 brug) | 14 → 81 | 19 | 7 |
| 1:20 | vej STORES (62) → PRIEST HOLE (63) (62:36 brug) | 81 → 82 → 62 | 19 | 7 |
| 1:20 | ånd nr. 8 (62:192 skyd) | 62 | 19 | 8 |
| 1:21 | vej HOT BATHS (27) → STAIRCASE (80); vej STAIRCASE (80) → HOT BATHS (27) (80:11 brug) | 62 → 82 → 81 → 80 | 19 | 8 |
| 1:21 | sætter noget i bevægelse (72:4 skyd) | 80 → 27 → 8 → 2 → 68 → 72 → 67 | 19 | 8 |
| 1:22 | flytter ting i N.EAST TOWER (67) (67:10 brug) | 67 | 19 | 8 |
| 1:22 | flytter ting i N.EAST TOWER (67) (67:14 brug) | 67 | 19 | 8 |
| 1:24 | ånd nr. 9 (76:170 skyd) | 67 → 72 → 68 → 76 | 19 | 9 |
| 1:25 | ånd nr. 10 (78:188 skyd) | 76 → 43 → 78 | 19 | 10 |
| 1:25 | ånd nr. 11 (78:170 skyd) | 78 | 19 | 11 |
| 1:25 | ånd nr. 12 (78:192 skyd) | 78 | 19 | 12 |
| 1:26 | vej WIZARD'S HUT (4) → CAVERN (84) (4:7 brug) | 78 → 43 → 1 → 4 | 18 | 12 |
| 1:27 | nøgle 2 (4:14 brug) | 4 | 18 | 12 |
| 1:31 | vej N.WEST TOWER (37) → LIBRARY (44) (37:13 brug) | 4 → 1 → 43 → 78 → 19 → 76 → 68 → 2 → 20 → 25 → 15 → 6 → 39 → 38 → 37 | 17 | 12 |
| 1:32 | vej LIBRARY (44) → LIBRARY (44); vej LIBRARY (44) → SHRINE (45) (44:25 brug) | 37 → 44 | 17 | 12 |
| 1:32 | mad eller tæller (44:41 gå) | 44 → 45 | 17 | 12 |
| 1:34 | vej N.WEST TOWER (37) → CURING ROOM (42) (37:24 brug) | 45 → 44 → 37 → 36 → 37 | 17 | 12 |
| 1:34 | ånd nr. 13 (77:188 skyd) | 37 → 77 | 17 | 13 |
| 1:38 | tæller i 53: 10 ×10 (53:20 skyd) | 77 → 37 → 10 → 9 → 8 → 103 → 80 → 27 → 80 → 81 → 82 → 62 → 51 → 52 → 53 | 17 | 13 |
| 1:38 | flytter ting i N.WEST TOWER (53) (53:18 brug) | 53 | 17 | 13 |
| 1:38 | flytter ting i N.WEST TOWER (53) (53:24 skyd) | 53 | 17 | 13 |
| 1:39 | vej N.WEST TOWER (53) → DISPLAY CHAMBER (60); vej DISPLAY CHAMBER (60) → N.WEST TOWER (53) (53:16 brug) | 53 → 61 → 53 | 17 | 13 |
| 1:41 | pentacle (bit 23) (61:22 brug) | 53 → 61 | 17 | 13 |
| 1:42 | flytter ting i N.EAST TOWER (51) (51:11 brug) | 61 → 53 → 52 → 51 → 62 → 51 | 17 | 13 |
| 1:45 | vej STAIRWELL (23) → S.EAST TOWER (49); vej STAIRWELL (24) → S.EAST TOWER (49); vej S.EAST TOWER (49) → STAIRWELL (24) (24:23 brug) | 51 → 62 → 82 → 81 → 14 → 35 → 34 → 33 → 23 → 24 | 17 | 13 |
| 1:48 | vej S.EAST TOWER (65) → STAIRWELL (24) (24:25 brug) | 24 → 49 → 24 | 17 | 13 |
| 1:54 | flytter ting i N.EAST TOWER (51) (51:10 brug) | 24 → 49 → 50 → 51 | 17 | 13 |
| 2:01 | pentacle (bit 22) (20:30 brug) | 51 → 50 → 49 → 24 → 23 → 33 → 34 → 35 → 14 → 81 → 103 → 8 → 2 → 20 → 25 → 15 → 6 → 39 → 6 → 39 → 40 → 20 | 17 | 13 |
| 2:03 | ånd nr. 14 (19:3 skyd) | 20 → 2 → 68 → 76 → 19 | 16 | 14 |
| 2:03 | flytter ting i GRANARY (19) (19:38 brug) | 19 | 16 | 14 |
| 2:03 | flytter ting i GRANARY (19) (19:48 brug) | 19 | 16 | 14 |
| 2:03 | flytter ting i GRANARY (19) (19:37 brug) | 19 | 16 | 14 |
| 2:03 | flytter ting i GRANARY (19) (19:45 brug) | 19 | 16 | 14 |
| 2:03 | flytter ting i GRANARY (19) (19:27 brug) | 19 | 16 | 14 |
| 2:04 | ånd nr. 15 (43:188 skyd) | 19 → 78 → 43 | 16 | 15 |
| 2:10 | nøgle 6 (45:35 brug) | 43 → 76 → 68 → 2 → 20 → 25 → 15 → 6 → 39 → 38 → 37 → 44 → 45 | 16 | 15 |
| 2:16 | flytter ting i N.WEST TOWER (37) (37:16 brug) | 45 → 44 → 37 | 16 | 15 |
| 2:23 | flytter ting i S.EAST TOWER (13) (13:20 brug) | 37 → 10 → 9 → 8 → 103 → 80 → 27 → 80 → 103 → 8 → 2 → 13 → 11 → 13 | 16 | 15 |
| 2:32 | flytter ting i N.EAST TOWER (51) (51:17 brug) | 13 → 2 → 20 → 41 → 33 → 23 → 49 → 50 → 51 | 16 | 15 |
| 2:33 | flytter ting i INN (64) (64:31 brug) | 51 → 64 | 19 | 15 |
| 2:33 | flytter ting i INN (64) (64:30 brug) | 64 | 22 | 15 |
| 2:47 | pentacle (bit 24) (60:32 brug) | 64 → 51 → 50 → 49 → 24 → 23 → 33 → 34 → 35 → 14 → 81 → 82 → 62 → 51 → 52 → 53 → 60 → 19 → 60 | 22 | 15 |
| 2:48 | mad eller tæller (43:30 brug) | 60 → 19 → 78 → 43 | 23 | 15 |
| 3:01 | vej WILDERNESS (1) → CAVERN (96) (1:52 brug) | 43 → 1 → 4 → 1 | 23 | 15 |
| 3:15 | flytter ting i S.EAST TOWER (49), BALLROOM (59) (49:16 brug) | 1 → 43 → 76 → 68 → 69 → 70 → 59 → 55 → 56 → 49 | 16 | 15 |
| 3:16 | flytter ting i DRAGON'S LAIR (21) (21:10 skyd) | 49 → 21 | 16 | 15 |
| 3:16 | flytter ting i DRAGON'S LAIR (21) (21:11 skyd) | 21 | 16 | 15 |
| 3:16 | flytter ting i DRAGON'S LAIR (21) (21:12 skyd) | 21 | 16 | 15 |
| 3:16 | flytter ting i DRAGON'S LAIR (21) (21:13 skyd) | 21 | 16 | 15 |
| 3:17 | flytter ting i DRAGON'S LAIR (21) (21:17 skyd) | 21 | 16 | 15 |
| 3:17 | flytter ting i DRAGON'S LAIR (21) (21:18 skyd) | 21 | 16 | 15 |
| 3:17 | flytter ting i DRAGON'S HOARD (58) (58:28 brug) | 21 → 58 | 16 | 15 |
| 3:17 | flytter ting i DRAGON'S HOARD (58) (58:9 brug) | 58 | 16 | 15 |
| 3:17 | pentacle (bit 25) (58:29 brug) | 58 | 16 | 15 |
| 3:28 | ånd nr. 16 (21:0 tid) | 58 → 21 | 15 | 16 |
| 3:29 | flytter ting i STAIRWELL (24), S.EAST TOWER (65) (65:32 brug) | 21 → 49 → 24 → 65 | 15 | 16 |
| 3:30 | vej S.EAST TOWER (65) → KING'S SOLAR (18) (65:13 brug) | 65 | 15 | 16 |
| 3:31 | flytter ting i S.EAST TOWER (65) (18:6 brug) | 65 → 18 | 15 | 16 |
| 3:31 | ånd nr. 17 (18:188 skyd) | 18 | 15 | 17 |
| 3:34 | vej EAST PASSAGE (66) → N.EAST TOWER (67) (66:5 gå) | 18 → 65 → 66 | 15 | 17 |
| 3:36 | flytter ting i N.EAST TOWER (67) (67:13 brug) | 66 → 67 | 15 | 17 |
| 3:36 | flytter ting i N.EAST TOWER (67) (67:12 brug) | 67 | 15 | 17 |
| 3:46 | flytter ting i S.EAST TOWER (65) (65:24 brug) | 67 → 66 → 65 → 18 → 65 | 15 | 17 |
| 3:58 | vej S.EAST TOWER (65) → MAGISTER (73) (65:29 brug) | 65 → 66 → 67 → 72 → 68 → 76 → 68 → 69 → 70 → 71 → 65 | 15 | 17 |
| 4:03 | pentacle (bit 13) (93:5 brug) | 65 → 71 → 70 → 69 → 68 → 2 → 93 | 13 | 17 |
| 4:08 | vej N.WEST TOWER (10) → CELLAR STEPS (31); vej CELLAR STEPS (31) → N.WEST TOWER (10) (31:7 brug) | 93 → 91 → 92 → 85 → 104 → 31 | 13 | 17 |
| 4:10 | flytter ting i DUNGEON (101) (98:7 gå) | 31 → 104 → 85 → 98 → 99 → 98 → 101 | 13 | 17 |
| 4:20 | flytter ting i DUNGEON (101) (101:0 tid) | 101 | 12 | 17 |
| 4:20 | ånd nr. 18 (101:27 skyd) | 101 | 12 | 18 |
| 4:24 | ånd nr. 19 (93:188 skyd) | 101 → 98 → 87 → 86 → 91 → 93 | 12 | 19 |
| 4:33 | pentacle (bit 12) (84:11 brug) | 93 → 91 → 92 → 85 → 104 → 31 → 10 → 9 → 8 → 103 → 80 → 27 → 80 → 103 → 8 → 2 → 68 → 76 → 43 → 1 → 4 → 84 | 10 | 19 |
| 4:37 | mad eller tæller (100:40 brug) | 84 → 85 → 98 → 100 | 13 | 19 |
| 4:39 | ånd nr. 20 (84:188 skyd) | 100 → 98 → 85 → 84 | 13 | 20 |
| 4:59 | pentacle (bit 16) (96:3 brug) | 84 → 85 → 104 → 31 → 10 → 9 → 8 → 103 → 80 → 27 → 80 → 103 → 8 → 2 → 68 → 76 → 43 → 1 → 4 → 1 → 96 | 11 | 20 |
| 5:03 | mad eller tæller (100:40 brug) | 96 → 90 → 89 → 88 → 87 → 86 → 85 → 98 → 100 | 14 | 20 |
| 5:12 | ånd nr. 21 (96:188 skyd) | 100 → 98 → 87 → 86 → 91 → 89 → 90 → 96 | 14 | 21 |
| 5:22 | pentacle (bit 15) (95:3 brug) | 96 → 90 → 89 → 88 → 87 → 86 → 85 → 104 → 31 → 10 → 16 → 2 → 83 → 95 | 11 | 21 |
| 5:24 | flytter ting i N.WEST TOWER (10) (10:28 brug) | 95 → 88 → 87 → 86 → 85 → 104 → 31 → 10 | 14 | 21 |
| 5:29 | ånd nr. 22 (95:188 skyd) | 10 → 31 → 104 → 85 → 86 → 87 → 88 → 95 | 14 | 22 |
| 5:36 | pentacle (bit 14) (94:5 brug) | 95 → 88 → 87 → 86 → 85 → 104 → 31 → 10 → 9 → 8 → 103 → 80 → 27 → 94 | 12 | 22 |
| 5:37 | ånd nr. 23 (94:188 skyd) | 94 | 12 | 23 |
| 5:40 | ånd nr. 24 (42:192 skyd) | 94 → 87 → 86 → 85 → 104 → 31 → 10 → 9 → 8 → 103 → 81 → 14 → 35 → 36 → 37 → 42 | 12 | 24 |
| 5:42 | ånd nr. 25 (99:170 skyd) | 42 → 37 → 10 → 31 → 104 → 85 → 98 → 99 | 12 | 25 |
| 5:43 | ånd nr. 26 (100:170 skyd) | 99 → 98 → 100 | 12 | 26 |
| 5:45 | åbner døren til PENTACLE VAULT (28:3 → 29) (28:10 brug) | 100 → 98 → 85 → 104 → 31 → 10 → 28 | 12 | 26 |
| 5:46 | nøgle 3 (29:18 brug) | 28 → 29 | 12 | 26 |
| 5:54 | vej MAGISTER (73) → CAPTIVE (74) (73:17 brug) | 29 → 28 → 10 → 9 → 8 → 2 → 68 → 69 → 70 → 71 → 65 → 73 | 11 | 26 |
| 5:56 | flytter ting i S.WEST TOWER (70) (70:9 brug) | 73 → 65 → 71 → 70 → 59 → 70 | 14 | 26 |
| 6:06 | Magister ramt 42 gange ×42 (73:14 skyd) | 70 → 71 → 65 → 73 | 11 | 26 |
| 6:08 | flytter ting i S.WEST TOWER (70) (70:10 brug) | 73 → 65 → 71 → 70 → 59 → 70 | 14 | 26 |
| 6:12 | Magister død, tronen væk; Magister ramt 43 gange; ånd nr. 27 (73:14 skyd) | 70 → 71 → 65 → 73 | 14 | 27 |
| 6:13 | ud til CAPTIVE (74): vundet (73:3 gå) | 73 → 74 | 14 | 27 |

### Prinsessen

| Tid | Delmål | Vej | Styrke | Ånder |
|---|---|---|---|---|
| 0:00 | flytter ting i WILDERNESS (1), GATEHOUSE (20) (1:28 skyd) | 1 | 16 | 0 |
| 0:04 | nøgle 2 (2:56 brug) | 1 → 2 | 16 | 0 |
| 0:04 | flytter ting i COURTYARD (2) (2:30 skyd) | 2 | 16 | 0 |
| 0:04 | ånd nr. 1 (2:49 skyd) | 2 | 16 | 1 |
| 0:07 | flytter ting i BELLTOWER (102) (102:12 brug) | 2 → 83 → 102 | 16 | 1 |
| 0:07 | pentacle (bit 26) (102:16 brug) | 102 | 16 | 1 |
| 0:12 | vej S.EAST TOWER (13) → KITCHEN (17) (13:32 brug) | 102 → 83 → 2 → 13 | 16 | 1 |
| 0:13 | nøgle 9 (17:29 brug) | 13 → 17 | 16 | 1 |
| 0:14 | vej S.EAST TOWER (13) → IGOR'S CHAMBER (22) (13:23 brug) | 17 → 13 | 16 | 1 |
| 0:14 | flytter ting i IGOR'S CHAMBER (22) (22:29 brug) | 13 → 22 | 16 | 1 |
| 0:15 | nøgle 5 (22:37 brug) | 22 | 16 | 1 |
| 0:15 | Igor ramt 5 gange; ånd nr. 2 ×5 (22:8 skyd) | 22 | 16 | 2 |
| 0:21 | vej GREAT HALL (6) → S.WEST TOWER (15) (15:14 brug) | 22 → 13 → 2 → 20 → 25 → 15 | 16 | 2 |
| 0:21 | ånd nr. 3 (6:192 skyd) | 15 → 6 | 16 | 3 |
| 0:29 | nøgle 8 (3:34 brug) | 6 → 15 → 25 → 20 → 26 → 13 → 2 → 3 | 16 | 3 |
| 0:29 | ånd nr. 4 (3:3 skyd) | 3 | 16 | 4 |
| 0:30 | flytter ting i STABLES (5) (5:21 brug) | 3 → 2 → 5 | 16 | 4 |
| 0:32 | nøgle 10 (2:11 brug) | 5 → 2 | 16 | 4 |
| 0:36 | vej N.EAST TOWER (8) → HOT BATHS (27); vej HOT BATHS (27) → N.EAST TOWER (8) (8:22 brug) | 2 → 8 | 16 | 4 |
| 0:36 | ånd nr. 5 (27:170 skyd) | 8 → 27 | 16 | 5 |
| 0:39 | vej HOT BATHS (27) → CAVERN (94) (27:20 brug) | 27 | 16 | 5 |
| 0:46 | vej N.WEST TOWER (10) → VAULT VESTIBULE (28) (10:24 brug) | 27 → 8 → 9 → 10 | 16 | 5 |
| 0:46 | nøgle 4 (28:11 brug) | 10 → 28 | 16 | 5 |
| 0:46 | ånd nr. 6 (28:192 skyd) | 28 | 16 | 6 |
| 0:48 | flytter ting i N.WEST TOWER (10) (10:22 skyd) | 28 → 10 | 16 | 6 |
| 0:48 | flytter ting i N.WEST TOWER (10) (10:17 brug) | 10 | 16 | 6 |
| 0:49 | vej N.WEST TOWER (10) → GUARD ROOM (30) (10:18 brug) | 10 | 16 | 6 |
| 0:53 | flytter ting i N.WEST TOWER (10) (10:16 brug) | 10 | 16 | 6 |
| 1:04 | vej STAIRWELL (11) → S.EAST TOWER (13); vej S.EAST TOWER (13) → STAIRWELL (11) (13:30 brug) | 10 → 9 → 8 → 2 → 13 | 16 | 6 |
| 1:05 | flytter ting i S.EAST TOWER (13) (13:13 brug) | 13 | 19 | 6 |
| 1:17 | vej S.EAST TOWER (33) → POTTERY (46) (33:11 brug) | 13 → 2 → 8 → 12 → 13 → 11 → 23 → 33 | 19 | 6 |
| 1:18 | stenrejse slået til (46:37 brug) | 33 → 46 | 19 | 6 |
| 1:19 | ånd nr. 7 (14:192 skyd) | 46 → 33 → 34 → 35 → 14 | 19 | 7 |
| 1:19 | vej STAIRCASE (81) → STAIRCASE (82); vej STAIRCASE (82) → STAIRCASE (81) (81:14 brug) | 14 → 81 | 19 | 7 |
| 1:20 | vej STORES (62) → PRIEST HOLE (63) (62:36 brug) | 81 → 82 → 62 | 19 | 7 |
| 1:20 | ånd nr. 8 (62:192 skyd) | 62 | 19 | 8 |
| 1:21 | vej HOT BATHS (27) → STAIRCASE (80); vej STAIRCASE (80) → HOT BATHS (27) (80:11 brug) | 62 → 82 → 81 → 80 | 19 | 8 |
| 1:21 | sætter noget i bevægelse (72:4 skyd) | 80 → 27 → 8 → 2 → 68 → 72 → 67 | 19 | 8 |
| 1:22 | flytter ting i N.EAST TOWER (67) (67:10 brug) | 67 | 19 | 8 |
| 1:22 | flytter ting i N.EAST TOWER (67) (67:14 brug) | 67 | 19 | 8 |
| 1:24 | ånd nr. 9 (76:170 skyd) | 67 → 72 → 68 → 76 | 19 | 9 |
| 1:25 | ånd nr. 10 (78:188 skyd) | 76 → 43 → 78 | 19 | 10 |
| 1:25 | ånd nr. 11 (78:170 skyd) | 78 | 19 | 11 |
| 1:25 | ånd nr. 12 (78:192 skyd) | 78 | 19 | 12 |
| 1:26 | vej WIZARD'S HUT (4) → CAVERN (84) (4:7 brug) | 78 → 43 → 1 → 4 | 18 | 12 |
| 1:27 | nøgle 1 (4:14 brug) | 4 | 18 | 12 |
| 1:31 | vej N.WEST TOWER (37) → LIBRARY (44) (37:13 brug) | 4 → 1 → 43 → 78 → 19 → 76 → 68 → 2 → 20 → 25 → 15 → 6 → 39 → 38 → 37 | 17 | 12 |
| 1:32 | vej LIBRARY (44) → LIBRARY (44); vej LIBRARY (44) → SHRINE (45) (44:25 brug) | 37 → 44 | 17 | 12 |
| 1:32 | mad eller tæller (44:41 gå) | 44 → 45 | 17 | 12 |
| 1:34 | vej N.WEST TOWER (37) → CURING ROOM (42) (37:24 brug) | 45 → 44 → 37 → 36 → 37 | 17 | 12 |
| 1:34 | ånd nr. 13 (77:188 skyd) | 37 → 77 | 17 | 13 |
| 1:38 | tæller i 53: 10 ×10 (53:20 skyd) | 77 → 37 → 10 → 9 → 8 → 103 → 80 → 27 → 80 → 81 → 82 → 62 → 51 → 52 → 53 | 17 | 13 |
| 1:38 | flytter ting i N.WEST TOWER (53) (53:18 brug) | 53 | 17 | 13 |
| 1:38 | flytter ting i N.WEST TOWER (53) (53:24 skyd) | 53 | 17 | 13 |
| 1:39 | vej N.WEST TOWER (53) → DISPLAY CHAMBER (60); vej DISPLAY CHAMBER (60) → N.WEST TOWER (53) (53:16 brug) | 53 → 61 → 53 | 17 | 13 |
| 1:41 | pentacle (bit 23) (61:22 brug) | 53 → 61 | 17 | 13 |
| 1:42 | flytter ting i N.EAST TOWER (51) (51:11 brug) | 61 → 53 → 52 → 51 → 62 → 51 | 17 | 13 |
| 1:45 | vej STAIRWELL (23) → S.EAST TOWER (49); vej STAIRWELL (24) → S.EAST TOWER (49); vej S.EAST TOWER (49) → STAIRWELL (24) (24:23 brug) | 51 → 62 → 82 → 81 → 14 → 35 → 34 → 33 → 23 → 24 | 17 | 13 |
| 1:48 | vej S.EAST TOWER (65) → STAIRWELL (24) (24:25 brug) | 24 → 49 → 24 | 17 | 13 |
| 1:54 | flytter ting i N.EAST TOWER (51) (51:10 brug) | 24 → 49 → 50 → 51 | 17 | 13 |
| 2:01 | pentacle (bit 22) (20:30 brug) | 51 → 50 → 49 → 24 → 23 → 33 → 34 → 35 → 14 → 81 → 103 → 8 → 2 → 20 → 25 → 15 → 6 → 39 → 6 → 39 → 40 → 20 | 17 | 13 |
| 2:03 | ånd nr. 14 (19:3 skyd) | 20 → 2 → 68 → 76 → 19 | 16 | 14 |
| 2:03 | flytter ting i GRANARY (19) (19:38 brug) | 19 | 16 | 14 |
| 2:03 | flytter ting i GRANARY (19) (19:48 brug) | 19 | 16 | 14 |
| 2:03 | flytter ting i GRANARY (19) (19:37 brug) | 19 | 16 | 14 |
| 2:03 | flytter ting i GRANARY (19) (19:45 brug) | 19 | 16 | 14 |
| 2:03 | flytter ting i GRANARY (19) (19:27 brug) | 19 | 16 | 14 |
| 2:04 | ånd nr. 15 (43:188 skyd) | 19 → 78 → 43 | 16 | 15 |
| 2:10 | nøgle 6 (45:35 brug) | 43 → 76 → 68 → 2 → 20 → 25 → 15 → 6 → 39 → 38 → 37 → 44 → 45 | 16 | 15 |
| 2:16 | flytter ting i N.WEST TOWER (37) (37:16 brug) | 45 → 44 → 37 | 16 | 15 |
| 2:23 | flytter ting i S.EAST TOWER (13) (13:20 brug) | 37 → 10 → 9 → 8 → 103 → 80 → 27 → 80 → 103 → 8 → 2 → 13 → 11 → 13 | 16 | 15 |
| 2:32 | flytter ting i N.EAST TOWER (51) (51:17 brug) | 13 → 2 → 20 → 41 → 33 → 23 → 49 → 50 → 51 | 16 | 15 |
| 2:33 | flytter ting i INN (64) (64:31 brug) | 51 → 64 | 19 | 15 |
| 2:33 | flytter ting i INN (64) (64:30 brug) | 64 | 22 | 15 |
| 2:47 | pentacle (bit 24) (60:32 brug) | 64 → 51 → 50 → 49 → 24 → 23 → 33 → 34 → 35 → 14 → 81 → 82 → 62 → 51 → 52 → 53 → 60 → 19 → 60 | 22 | 15 |
| 2:48 | mad eller tæller (43:30 brug) | 60 → 19 → 78 → 43 | 23 | 15 |
| 3:01 | vej WILDERNESS (1) → CAVERN (96) (1:52 brug) | 43 → 1 → 4 → 1 | 23 | 15 |
| 3:15 | flytter ting i S.EAST TOWER (49), BALLROOM (59) (49:16 brug) | 1 → 43 → 76 → 68 → 69 → 70 → 59 → 55 → 56 → 49 | 16 | 15 |
| 3:16 | flytter ting i DRAGON'S LAIR (21) (21:10 skyd) | 49 → 21 | 16 | 15 |
| 3:16 | flytter ting i DRAGON'S LAIR (21) (21:11 skyd) | 21 | 16 | 15 |
| 3:16 | flytter ting i DRAGON'S LAIR (21) (21:12 skyd) | 21 | 16 | 15 |
| 3:16 | flytter ting i DRAGON'S LAIR (21) (21:13 skyd) | 21 | 16 | 15 |
| 3:17 | flytter ting i DRAGON'S LAIR (21) (21:17 skyd) | 21 | 16 | 15 |
| 3:17 | flytter ting i DRAGON'S LAIR (21) (21:18 skyd) | 21 | 16 | 15 |
| 3:17 | flytter ting i DRAGON'S HOARD (58) (58:28 brug) | 21 → 58 | 16 | 15 |
| 3:17 | flytter ting i DRAGON'S HOARD (58) (58:9 brug) | 58 | 16 | 15 |
| 3:17 | pentacle (bit 25) (58:29 brug) | 58 | 16 | 15 |
| 3:28 | ånd nr. 16 (21:0 tid) | 58 → 21 | 15 | 16 |
| 3:29 | flytter ting i STAIRWELL (24), S.EAST TOWER (65) (65:32 brug) | 21 → 49 → 24 → 65 | 15 | 16 |
| 3:30 | vej S.EAST TOWER (65) → KING'S SOLAR (18) (65:13 brug) | 65 | 15 | 16 |
| 3:31 | flytter ting i S.EAST TOWER (65) (18:6 brug) | 65 → 18 | 15 | 16 |
| 3:31 | ånd nr. 17 (18:188 skyd) | 18 | 15 | 17 |
| 3:34 | vej EAST PASSAGE (66) → N.EAST TOWER (67) (66:5 gå) | 18 → 65 → 66 | 15 | 17 |
| 3:36 | flytter ting i N.EAST TOWER (67) (67:13 brug) | 66 → 67 | 15 | 17 |
| 3:36 | flytter ting i N.EAST TOWER (67) (67:12 brug) | 67 | 15 | 17 |
| 3:46 | flytter ting i S.EAST TOWER (65) (65:24 brug) | 67 → 66 → 65 → 18 → 65 | 15 | 17 |
| 3:58 | vej S.EAST TOWER (65) → MAGISTER (73) (65:29 brug) | 65 → 66 → 67 → 72 → 68 → 76 → 68 → 69 → 70 → 71 → 65 | 15 | 17 |
| 4:03 | pentacle (bit 13) (93:5 brug) | 65 → 71 → 70 → 69 → 68 → 2 → 93 | 13 | 17 |
| 4:08 | vej N.WEST TOWER (10) → CELLAR STEPS (31); vej CELLAR STEPS (31) → N.WEST TOWER (10) (31:7 brug) | 93 → 91 → 92 → 85 → 104 → 31 | 13 | 17 |
| 4:10 | flytter ting i DUNGEON (101) (98:7 gå) | 31 → 104 → 85 → 98 → 99 → 98 → 101 | 13 | 17 |
| 4:20 | flytter ting i DUNGEON (101) (101:0 tid) | 101 | 12 | 17 |
| 4:20 | ånd nr. 18 (101:27 skyd) | 101 | 12 | 18 |
| 4:24 | ånd nr. 19 (93:188 skyd) | 101 → 98 → 87 → 86 → 91 → 93 | 12 | 19 |
| 4:33 | pentacle (bit 12) (84:11 brug) | 93 → 91 → 92 → 85 → 104 → 31 → 10 → 9 → 8 → 103 → 80 → 27 → 80 → 103 → 8 → 2 → 68 → 76 → 43 → 1 → 4 → 84 | 10 | 19 |
| 4:37 | mad eller tæller (100:40 brug) | 84 → 85 → 98 → 100 | 13 | 19 |
| 4:39 | ånd nr. 20 (84:188 skyd) | 100 → 98 → 85 → 84 | 13 | 20 |
| 4:59 | pentacle (bit 16) (96:3 brug) | 84 → 85 → 104 → 31 → 10 → 9 → 8 → 103 → 80 → 27 → 80 → 103 → 8 → 2 → 68 → 76 → 43 → 1 → 4 → 1 → 96 | 11 | 20 |
| 5:03 | mad eller tæller (100:40 brug) | 96 → 90 → 89 → 88 → 87 → 86 → 85 → 98 → 100 | 14 | 20 |
| 5:12 | ånd nr. 21 (96:188 skyd) | 100 → 98 → 87 → 86 → 91 → 89 → 90 → 96 | 14 | 21 |
| 5:22 | pentacle (bit 15) (95:3 brug) | 96 → 90 → 89 → 88 → 87 → 86 → 85 → 104 → 31 → 10 → 16 → 2 → 83 → 95 | 11 | 21 |
| 5:24 | flytter ting i N.WEST TOWER (10) (10:28 brug) | 95 → 88 → 87 → 86 → 85 → 104 → 31 → 10 | 14 | 21 |
| 5:29 | ånd nr. 22 (95:188 skyd) | 10 → 31 → 104 → 85 → 86 → 87 → 88 → 95 | 14 | 22 |
| 5:35 | pentacle (bit 14) (17:11 brug) | 95 → 88 → 87 → 86 → 85 → 104 → 31 → 10 → 16 → 2 → 13 → 17 | 14 | 22 |
| 5:38 | ånd nr. 23 (94:188 skyd) | 17 → 13 → 2 → 8 → 9 → 10 → 31 → 104 → 85 → 86 → 87 → 94 | 14 | 23 |
| 5:42 | ånd nr. 24 (42:192 skyd) | 94 → 87 → 86 → 85 → 104 → 31 → 10 → 9 → 8 → 103 → 81 → 14 → 35 → 36 → 37 → 42 | 13 | 24 |
| 5:44 | ånd nr. 25 (99:170 skyd) | 42 → 37 → 10 → 31 → 104 → 85 → 98 → 99 | 13 | 25 |
| 5:44 | ånd nr. 26 (100:170 skyd) | 99 → 98 → 100 | 13 | 26 |
| 5:47 | åbner døren til PENTACLE VAULT (28:3 → 29) (28:10 brug) | 100 → 98 → 85 → 104 → 31 → 10 → 28 | 13 | 26 |
| 5:47 | nøgle 3 (29:18 brug) | 28 → 29 | 13 | 26 |
| 5:56 | vej MAGISTER (73) → CAPTIVE (74) (73:17 brug) | 29 → 28 → 10 → 9 → 8 → 2 → 68 → 69 → 70 → 71 → 65 → 73 | 12 | 26 |
| 5:58 | Magister ramt 14 gange ×14 (73:14 skyd) | 73 | 11 | 26 |
| 6:00 | flytter ting i S.WEST TOWER (70) (70:9 brug) | 73 → 65 → 71 → 70 → 59 → 70 | 14 | 26 |
| 6:07 | Magister død, tronen væk; Magister ramt 43 gange; ånd nr. 27 ×29 (73:14 skyd) | 70 → 71 → 65 → 73 | 12 | 27 |
| 6:08 | ud til CAPTIVE (74): vundet (73:3 gå) | 73 → 74 | 12 | 27 |

### Skaberens genvej

| Tid | Delmål | Vej | Styrke | Ånder |
|---|---|---|---|---|
| 0:00 | tæller til 12; så kommer felterne 1:36, 1:37, 1:55 og 1:56 frem ×12 (1:59 brug) | 1 | 16 | 0 |
| 0:00 | nøgle 1; nøgle 2; nøgle 3; nøgle 4 (1:55 skyd) | 1 | 16 | 0 |
| 0:00 | pentacle (bit 12); pentacle (bit 13); pentacle (bit 14); pentacle (bit 15) (1:56 skyd) | 1 | 16 | 0 |
| 0:00 | flytter ting i WILDERNESS (1), GATEHOUSE (20) (1:28 skyd) | 1 | 16 | 0 |
| 0:04 | flytter ting i WILDERNESS (1), COURTYARD (2), GATEHOUSE (20) (2:30 skyd) | 1 → 2 | 16 | 0 |
| 0:04 | ånd nr. 1 (2:49 skyd) | 2 | 16 | 1 |
| 0:07 | vej S.EAST TOWER (13) → KITCHEN (17) (13:32 brug) | 2 → 13 | 13 | 1 |
| 0:07 | vej S.EAST TOWER (13) → IGOR'S CHAMBER (22) (13:23 brug) | 13 | 13 | 1 |
| 0:08 | flytter ting i IGOR'S CHAMBER (22) (22:29 brug) | 13 → 22 | 12 | 1 |
| 0:08 | Igor ramt 5 gange; ånd nr. 2 ×5 (22:8 skyd) | 22 | 12 | 2 |
| 0:13 | vej GREAT HALL (6) → S.WEST TOWER (15) (15:14 brug) | 22 → 13 → 2 → 20 → 25 → 15 | 12 | 2 |
| 0:14 | ånd nr. 3 (6:192 skyd) | 15 → 6 | 12 | 3 |
| 0:22 | ånd nr. 4 (3:3 skyd) | 6 → 15 → 25 → 20 → 26 → 13 → 2 → 3 | 12 | 4 |
| 0:23 | flytter ting i STABLES (5) (5:21 brug) | 3 → 2 → 5 | 12 | 4 |
| 0:27 | vej N.EAST TOWER (8) → HOT BATHS (27); vej HOT BATHS (27) → N.EAST TOWER (8) (8:22 brug) | 5 → 2 → 8 | 12 | 4 |
| 0:28 | ånd nr. 5 (27:170 skyd) | 8 → 27 | 12 | 5 |
| 0:31 | vej HOT BATHS (27) → CAVERN (94) (27:20 brug) | 27 | 12 | 5 |
| 0:38 | vej N.WEST TOWER (10) → VAULT VESTIBULE (28) (10:24 brug) | 27 → 8 → 9 → 10 | 12 | 5 |
| 0:38 | ånd nr. 6 (28:192 skyd) | 10 → 28 | 12 | 6 |
| 0:40 | flytter ting i N.WEST TOWER (10) (10:22 skyd) | 28 → 10 | 12 | 6 |
| 0:40 | flytter ting i N.WEST TOWER (10) (10:17 brug) | 10 | 12 | 6 |
| 0:41 | vej N.WEST TOWER (10) → GUARD ROOM (30) (10:18 brug) | 10 | 12 | 6 |
| 0:44 | flytter ting i N.WEST TOWER (10) (10:16 brug) | 10 | 12 | 6 |
| 0:56 | vej STAIRWELL (11) → S.EAST TOWER (13); vej S.EAST TOWER (13) → STAIRWELL (11) (13:30 brug) | 10 → 9 → 8 → 2 → 13 | 12 | 6 |
| 0:57 | flytter ting i S.EAST TOWER (13) (13:13 brug) | 13 | 15 | 6 |
| 0:58 | flytter ting i KITCHEN (17) (17:23 brug) | 13 → 17 | 18 | 6 |
| 0:59 | flytter ting i KITCHEN (17) (17:24 brug) | 17 | 21 | 6 |
| 1:12 | vej S.EAST TOWER (33) → POTTERY (46) (33:11 brug) | 17 → 13 → 2 → 8 → 12 → 13 → 11 → 23 → 33 | 21 | 6 |
| 1:12 | stenrejse slået til (46:37 brug) | 33 → 46 | 21 | 6 |
| 1:13 | ånd nr. 7 (14:192 skyd) | 46 → 33 → 34 → 35 → 14 | 21 | 7 |
| 1:14 | vej STAIRCASE (81) → STAIRCASE (82); vej STAIRCASE (82) → STAIRCASE (81) (81:14 brug) | 14 → 81 | 21 | 7 |
| 1:14 | vej STORES (62) → PRIEST HOLE (63) (62:36 brug) | 81 → 82 → 62 | 21 | 7 |
| 1:14 | ånd nr. 8 (62:192 skyd) | 62 | 21 | 8 |
| 1:15 | vej HOT BATHS (27) → STAIRCASE (80); vej STAIRCASE (80) → HOT BATHS (27) (80:11 brug) | 62 → 82 → 81 → 80 | 21 | 8 |
| 1:16 | sætter noget i bevægelse (72:4 skyd) | 80 → 27 → 8 → 2 → 68 → 72 → 67 | 21 | 8 |
| 1:17 | flytter ting i N.EAST TOWER (67) (67:10 brug) | 67 | 21 | 8 |
| 1:17 | flytter ting i N.EAST TOWER (67) (67:14 brug) | 67 | 21 | 8 |
| 1:19 | ånd nr. 9 (76:170 skyd) | 67 → 72 → 68 → 76 | 21 | 9 |
| 1:19 | ånd nr. 10 (78:188 skyd) | 76 → 43 → 78 | 21 | 10 |
| 1:19 | ånd nr. 11 (78:170 skyd) | 78 | 21 | 11 |
| 1:19 | ånd nr. 12 (78:192 skyd) | 78 | 21 | 12 |
| 1:20 | vej WIZARD'S HUT (4) → CAVERN (84) (4:7 brug) | 78 → 43 → 1 → 4 | 20 | 12 |
| 1:24 | vej N.WEST TOWER (37) → LIBRARY (44) (37:13 brug) | 4 → 1 → 43 → 76 → 68 → 2 → 20 → 25 → 15 → 6 → 39 → 38 → 37 | 20 | 12 |
| 1:24 | vej LIBRARY (44) → LIBRARY (44); vej LIBRARY (44) → SHRINE (45) (44:25 brug) | 37 → 44 | 20 | 12 |
| 1:25 | mad eller tæller (44:41 gå) | 44 → 45 | 20 | 12 |
| 1:26 | vej N.WEST TOWER (37) → CURING ROOM (42) (37:24 brug) | 45 → 44 → 37 → 36 → 37 | 20 | 12 |
| 1:27 | ånd nr. 13 (77:188 skyd) | 37 → 77 | 20 | 13 |
| 1:31 | tæller i 53: 10 ×10 (53:20 skyd) | 77 → 37 → 10 → 9 → 8 → 103 → 80 → 27 → 80 → 81 → 82 → 62 → 51 → 52 → 53 | 20 | 13 |
| 1:31 | flytter ting i N.WEST TOWER (53) (53:18 brug) | 53 | 20 | 13 |
| 1:31 | flytter ting i N.WEST TOWER (53) (53:24 skyd) | 53 | 20 | 13 |
| 1:32 | vej N.WEST TOWER (53) → DISPLAY CHAMBER (60); vej DISPLAY CHAMBER (60) → N.WEST TOWER (53) (53:16 brug) | 53 → 61 → 53 | 20 | 13 |
| 1:33 | flytter ting i N.EAST TOWER (51) (51:11 brug) | 53 → 52 → 51 → 62 → 51 | 20 | 13 |
| 1:36 | vej STAIRWELL (23) → S.EAST TOWER (49); vej STAIRWELL (24) → S.EAST TOWER (49); vej S.EAST TOWER (49) → STAIRWELL (24) (24:23 brug) | 51 → 62 → 82 → 81 → 14 → 35 → 34 → 33 → 23 → 24 | 20 | 13 |
| 1:38 | vej S.EAST TOWER (65) → STAIRWELL (24) (24:25 brug) | 24 → 49 → 24 | 20 | 13 |
| 1:44 | flytter ting i N.EAST TOWER (51) (51:10 brug) | 24 → 49 → 50 → 51 | 20 | 13 |
| 1:49 | ånd nr. 14 (19:3 skyd) | 51 → 50 → 49 → 24 → 23 → 33 → 34 → 35 → 14 → 81 → 103 → 8 → 2 → 68 → 76 → 19 | 19 | 14 |
| 1:49 | ånd nr. 15 (43:188 skyd) | 19 → 76 → 43 | 19 | 15 |
| 1:53 | mad eller tæller ×2 (37:16 brug) | 43 → 76 → 68 → 2 → 8 → 103 → 81 → 14 → 35 | 19 | 15 |
| 1:59 | flytter ting i N.WEST TOWER (37) (37:16 brug) | 35 → 36 → 37 → 77 → 37 | 19 | 15 |
| 2:06 | flytter ting i S.EAST TOWER (13) (13:20 brug) | 37 → 10 → 9 → 8 → 103 → 80 → 27 → 80 → 103 → 8 → 2 → 8 → 12 → 13 | 19 | 15 |
| 2:15 | flytter ting i N.EAST TOWER (51) (51:17 brug) | 13 → 2 → 20 → 41 → 33 → 23 → 49 → 50 → 51 | 19 | 15 |
| 2:27 | flytter ting i S.EAST TOWER (49), BALLROOM (59) (49:16 brug) | 51 → 50 → 49 → 24 → 23 → 33 → 34 → 35 → 14 → 81 → 103 → 8 → 2 → 68 → 69 → 70 → 59 → 55 → 56 → 49 | 12 | 15 |
| 2:27 | flytter ting i DRAGON'S LAIR (21) (21:10 skyd) | 49 → 21 | 12 | 15 |
| 2:27 | flytter ting i DRAGON'S LAIR (21) (21:11 skyd) | 21 | 12 | 15 |
| 2:28 | flytter ting i DRAGON'S LAIR (21) (21:12 skyd) | 21 | 11 | 15 |
| 2:28 | flytter ting i CARPENTER'S (57) (57:18 brug) | 21 → 49 → 57 | 14 | 15 |
| 2:29 | flytter ting i DRAGON'S LAIR (21) (21:13 skyd) | 57 → 49 → 21 | 14 | 15 |
| 2:29 | flytter ting i DRAGON'S LAIR (21) (21:17 skyd) | 21 | 14 | 15 |
| 2:30 | flytter ting i DRAGON'S LAIR (21) (21:18 skyd) | 21 | 13 | 15 |
| 2:40 | ånd nr. 16 (21:0 tid) | 21 | 13 | 16 |
| 2:41 | flytter ting i STAIRWELL (24), S.EAST TOWER (65) (65:32 brug) | 21 → 49 → 24 → 65 | 13 | 16 |
| 2:42 | vej S.EAST TOWER (65) → KING'S SOLAR (18) (65:13 brug) | 65 | 13 | 16 |
| 2:43 | flytter ting i S.EAST TOWER (65) (18:6 brug) | 65 → 18 | 13 | 16 |
| 2:43 | ånd nr. 17 (18:188 skyd) | 18 | 13 | 17 |
| 2:46 | vej EAST PASSAGE (66) → N.EAST TOWER (67) (66:5 gå) | 18 → 65 → 66 | 13 | 17 |
| 2:48 | flytter ting i N.EAST TOWER (67) (67:13 brug) | 66 → 67 | 13 | 17 |
| 2:48 | flytter ting i N.EAST TOWER (67) (67:12 brug) | 67 | 13 | 17 |
| 2:59 | flytter ting i S.EAST TOWER (65) (65:24 brug) | 67 → 66 → 65 → 18 → 65 | 13 | 17 |
| 3:11 | vej S.EAST TOWER (65) → MAGISTER (73) (65:29 brug) | 65 → 66 → 67 → 72 → 68 → 76 → 68 → 69 → 70 → 71 → 65 | 13 | 17 |
| 3:20 | vej N.WEST TOWER (10) → CELLAR STEPS (31); vej CELLAR STEPS (31) → N.WEST TOWER (10) (31:7 brug) | 65 → 71 → 70 → 69 → 68 → 76 → 43 → 1 → 4 → 84 → 85 → 104 → 31 | 11 | 17 |
| 3:20 | flytter ting i N.WEST TOWER (10) (10:28 brug) | 31 → 10 | 14 | 17 |
| 3:22 | flytter ting i DUNGEON (101) (98:7 gå) | 10 → 31 → 104 → 85 → 98 → 99 → 98 → 101 | 14 | 17 |
| 3:32 | flytter ting i DUNGEON (101) (101:0 tid) | 101 | 12 | 17 |
| 3:32 | ånd nr. 18 (101:27 skyd) | 101 | 12 | 18 |
| 3:34 | ånd nr. 19 (93:188 skyd) | 101 → 98 → 85 → 104 → 31 → 10 → 16 → 2 → 93 | 10 | 19 |
| 3:36 | flytter ting i CATACOMBS (91) (91:5 brug) | 93 → 91 | 13 | 19 |
| 3:38 | ånd nr. 20 (84:188 skyd) | 91 → 92 → 85 → 84 | 13 | 20 |
| 3:48 | ånd nr. 21 (96:188 skyd) | 84 → 85 → 86 → 87 → 88 → 89 → 90 → 96 | 13 | 21 |
| 3:58 | ånd nr. 22 (95:188 skyd) | 96 → 90 → 89 → 88 → 87 → 86 → 85 → 104 → 31 → 10 → 16 → 2 → 83 → 95 | 11 | 22 |
| 4:00 | mad eller tæller (100:40 brug) | 95 → 88 → 87 → 86 → 85 → 98 → 100 | 14 | 22 |
| 4:01 | ånd nr. 23 (94:188 skyd) | 100 → 98 → 87 → 94 | 14 | 23 |
| 4:04 | ånd nr. 24 (42:192 skyd) | 94 → 87 → 86 → 85 → 104 → 31 → 10 → 9 → 8 → 103 → 81 → 14 → 35 → 36 → 37 → 42 | 14 | 24 |
| 4:07 | ånd nr. 25 (99:170 skyd) | 42 → 37 → 10 → 31 → 104 → 85 → 98 → 99 | 14 | 25 |
| 4:07 | ånd nr. 26 (100:170 skyd) | 99 → 98 → 100 | 14 | 26 |
| 4:16 | vej MAGISTER (73) → CAPTIVE (74) (73:17 brug) | 100 → 98 → 85 → 104 → 31 → 10 → 9 → 8 → 103 → 80 → 27 → 80 → 103 → 8 → 2 → 68 → 69 → 70 → 71 → 65 → 73 | 14 | 26 |
| 4:22 | Magister ramt 38 gange ×38 (73:14 skyd) | 73 | 11 | 26 |
| 4:24 | flytter ting i S.WEST TOWER (70) (70:9 brug) | 73 → 65 → 71 → 70 → 59 → 70 | 14 | 26 |
| 4:28 | Magister død, tronen væk; Magister ramt 43 gange; ånd nr. 27 ×5 (73:14 skyd) | 70 → 71 → 65 → 73 | 13 | 27 |
| 4:29 | ud til CAPTIVE (74): vundet (73:3 gå) | 73 → 74 | 13 | 27 |

### Dørkanten

| Tid | Delmål | Vej | Styrke | Ånder |
|---|---|---|---|---|
| 0:00 | flytter ting i WILDERNESS (1), GATEHOUSE (20) (1:28 skyd) | 1 | 16 | 0 |
| 0:04 | nøgle 1 (2:56 brug) | 1 → 2 | 16 | 0 |
| 0:04 | flytter ting i COURTYARD (2) (2:30 skyd) | 2 | 16 | 0 |
| 0:04 | ånd nr. 1 (2:49 skyd) | 2 | 16 | 1 |
| 0:07 | flytter ting i BELLTOWER (102) (102:12 brug) | 2 → 83 → 102 | 16 | 1 |
| 0:07 | pentacle (bit 26) (102:16 brug) | 102 | 16 | 1 |
| 0:12 | vej S.EAST TOWER (13) → KITCHEN (17) (13:32 brug) | 102 → 83 → 2 → 13 | 16 | 1 |
| 0:13 | nøgle 9 (17:29 brug) | 13 → 17 | 16 | 1 |
| 0:14 | vej S.EAST TOWER (13) → IGOR'S CHAMBER (22) (13:23 brug) | 17 → 13 | 16 | 1 |
| 0:14 | flytter ting i IGOR'S CHAMBER (22) (22:29 brug) | 13 → 22 | 16 | 1 |
| 0:15 | nøgle 5 (22:37 brug) | 22 | 16 | 1 |
| 0:15 | Igor ramt 5 gange; ånd nr. 2 ×5 (22:8 skyd) | 22 | 16 | 2 |
| 0:21 | vej GREAT HALL (6) → S.WEST TOWER (15) (15:14 brug) | 22 → 13 → 2 → 20 → 25 → 15 | 16 | 2 |
| 0:21 | ånd nr. 3 (6:192 skyd) | 15 → 6 | 16 | 3 |
| 0:29 | nøgle 8 (3:34 brug) | 6 → 15 → 25 → 20 → 26 → 13 → 2 → 3 | 16 | 3 |
| 0:29 | ånd nr. 4 (3:3 skyd) | 3 | 16 | 4 |
| 0:30 | flytter ting i STABLES (5) (5:21 brug) | 3 → 2 → 5 | 16 | 4 |
| 0:32 | nøgle 4 (2:11 brug) | 5 → 2 | 16 | 4 |
| 0:36 | vej N.EAST TOWER (8) → HOT BATHS (27); vej HOT BATHS (27) → N.EAST TOWER (8) (8:22 brug) | 2 → 8 | 16 | 4 |
| 0:36 | ånd nr. 5 (27:170 skyd) | 8 → 27 | 16 | 5 |
| 0:39 | vej HOT BATHS (27) → CAVERN (94) (27:20 brug) | 27 | 16 | 5 |
| 0:46 | vej N.WEST TOWER (10) → VAULT VESTIBULE (28) (10:24 brug) | 27 → 8 → 9 → 10 | 16 | 5 |
| 0:46 | nøgle 10 (28:11 brug) | 10 → 28 | 16 | 5 |
| 0:46 | ånd nr. 6 (28:192 skyd) | 28 | 16 | 6 |
| 0:48 | flytter ting i N.WEST TOWER (10) (10:22 skyd) | 28 → 10 | 16 | 6 |
| 0:48 | flytter ting i N.WEST TOWER (10) (10:17 brug) | 10 | 16 | 6 |
| 0:49 | vej N.WEST TOWER (10) → GUARD ROOM (30) (10:18 brug) | 10 | 16 | 6 |
| 0:53 | flytter ting i N.WEST TOWER (10) (10:16 brug) | 10 | 16 | 6 |
| 1:04 | vej STAIRWELL (11) → S.EAST TOWER (13); vej S.EAST TOWER (13) → STAIRWELL (11) (13:30 brug) | 10 → 9 → 8 → 2 → 13 | 16 | 6 |
| 1:05 | flytter ting i S.EAST TOWER (13) (13:13 brug) | 13 | 19 | 6 |
| 1:17 | vej S.EAST TOWER (33) → POTTERY (46) (33:11 brug) | 13 → 2 → 8 → 12 → 13 → 11 → 23 → 33 | 19 | 6 |
| 1:18 | stenrejse slået til (46:37 brug) | 33 → 46 | 19 | 6 |
| 1:19 | ånd nr. 7 (14:192 skyd) | 46 → 33 → 34 → 35 → 14 | 19 | 7 |
| 1:19 | vej STAIRCASE (81) → STAIRCASE (82); vej STAIRCASE (82) → STAIRCASE (81) (81:14 brug) | 14 → 81 | 19 | 7 |
| 1:20 | vej STORES (62) → PRIEST HOLE (63) (62:36 brug) | 81 → 82 → 62 | 19 | 7 |
| 1:20 | ånd nr. 8 (62:192 skyd) | 62 | 19 | 8 |
| 1:21 | vej HOT BATHS (27) → STAIRCASE (80); vej STAIRCASE (80) → HOT BATHS (27) (80:11 brug) | 62 → 82 → 81 → 80 | 19 | 8 |
| 1:21 | sætter noget i bevægelse (72:4 skyd) | 80 → 27 → 8 → 2 → 68 → 72 → 67 | 19 | 8 |
| 1:22 | flytter ting i N.EAST TOWER (67) (67:10 brug) | 67 | 19 | 8 |
| 1:22 | flytter ting i N.EAST TOWER (67) (67:14 brug) | 67 | 19 | 8 |
| 1:24 | ånd nr. 9 (76:170 skyd) | 67 → 72 → 68 → 76 | 19 | 9 |
| 1:25 | ånd nr. 10 (78:188 skyd) | 76 → 43 → 78 | 19 | 10 |
| 1:25 | ånd nr. 11 (78:170 skyd) | 78 | 19 | 11 |
| 1:25 | ånd nr. 12 (78:192 skyd) | 78 | 19 | 12 |
| 1:26 | vej WIZARD'S HUT (4) → CAVERN (84) (4:7 brug) | 78 → 43 → 1 → 4 | 18 | 12 |
| 1:27 | nøgle 2 (4:14 brug) | 4 | 18 | 12 |
| 1:31 | vej N.WEST TOWER (37) → LIBRARY (44) (37:13 brug) | 4 → 1 → 43 → 78 → 19 → 76 → 68 → 2 → 20 → 25 → 15 → 6 → 39 → 38 → 37 | 17 | 12 |
| 1:32 | vej LIBRARY (44) → LIBRARY (44); vej LIBRARY (44) → SHRINE (45) (44:25 brug) | 37 → 44 | 17 | 12 |
| 1:32 | mad eller tæller (44:41 gå) | 44 → 45 | 17 | 12 |
| 1:34 | vej N.WEST TOWER (37) → CURING ROOM (42) (37:24 brug) | 45 → 44 → 37 → 36 → 37 | 17 | 12 |
| 1:34 | ånd nr. 13 (77:188 skyd) | 37 → 42 → 77 | 17 | 13 |
| 1:37 | flytter ting i N.WEST TOWER (53) (53:24 skyd) | 77 → 37 → 10 → 9 → 8 → 103 → 80 → 27 → 80 → 81 → 82 → 62 → 51 → 52 → 53 | 17 | 13 |
| 1:38 | vej N.WEST TOWER (53) → DISPLAY CHAMBER (60); vej DISPLAY CHAMBER (60) → N.WEST TOWER (53) (53:16 brug) | 53 → 61 → 53 | 17 | 13 |
| 1:39 | pentacle (bit 23) (61:22 brug) | 53 → 61 | 17 | 13 |
| 1:42 | flytter ting i N.EAST TOWER (51) (51:11 brug) | 61 → 53 → 52 → 51 → 62 → 51 | 17 | 13 |
| 1:45 | vej STAIRWELL (23) → S.EAST TOWER (49); vej STAIRWELL (24) → S.EAST TOWER (49); vej S.EAST TOWER (49) → STAIRWELL (24) (24:23 brug) | 51 → 62 → 82 → 81 → 14 → 35 → 34 → 33 → 23 → 24 | 17 | 13 |
| 1:48 | vej S.EAST TOWER (65) → STAIRWELL (24) (24:25 brug) | 24 → 49 → 24 | 17 | 13 |
| 1:54 | flytter ting i N.EAST TOWER (51) (51:10 brug) | 24 → 49 → 50 → 51 | 17 | 13 |
| 2:01 | pentacle (bit 22) (20:30 brug) | 51 → 50 → 49 → 24 → 23 → 33 → 34 → 35 → 14 → 81 → 103 → 8 → 2 → 20 → 25 → 15 → 6 → 39 → 6 → 39 → 40 → 20 | 17 | 13 |
| 2:03 | ånd nr. 14 (19:3 skyd) | 20 → 2 → 68 → 76 → 19 | 16 | 14 |
| 2:03 | flytter ting i GRANARY (19) (19:38 brug) | 19 | 16 | 14 |
| 2:03 | flytter ting i GRANARY (19) (19:48 brug) | 19 | 16 | 14 |
| 2:03 | flytter ting i GRANARY (19) (19:37 brug) | 19 | 16 | 14 |
| 2:03 | flytter ting i GRANARY (19) (19:45 brug) | 19 | 16 | 14 |
| 2:03 | flytter ting i GRANARY (19) (19:27 brug) | 19 | 16 | 14 |
| 2:04 | ånd nr. 15 (43:188 skyd) | 19 → 78 → 43 | 16 | 15 |
| 2:10 | nøgle 6 (45:35 brug) | 43 → 76 → 68 → 2 → 20 → 25 → 15 → 6 → 39 → 38 → 37 → 44 → 45 | 16 | 15 |
| 2:16 | flytter ting i N.WEST TOWER (37) (37:16 brug) | 45 → 44 → 37 | 16 | 15 |
| 2:23 | flytter ting i S.EAST TOWER (13) (13:20 brug) | 37 → 10 → 9 → 8 → 103 → 80 → 27 → 80 → 103 → 8 → 2 → 13 → 11 → 13 | 16 | 15 |
| 2:32 | flytter ting i N.EAST TOWER (51) (51:17 brug) | 13 → 2 → 20 → 41 → 33 → 23 → 49 → 50 → 51 | 16 | 15 |
| 2:33 | flytter ting i INN (64) (64:31 brug) | 51 → 64 | 19 | 15 |
| 2:33 | flytter ting i INN (64) (64:30 brug) | 64 | 22 | 15 |
| 2:47 | pentacle (bit 24) (60:32 brug) | 64 → 51 → 50 → 49 → 24 → 23 → 33 → 34 → 35 → 14 → 81 → 82 → 62 → 51 → 52 → 53 → 60 → 19 → 60 | 22 | 15 |
| 2:48 | mad eller tæller (43:30 brug) | 60 → 19 → 78 → 43 | 23 | 15 |
| 3:01 | vej WILDERNESS (1) → CAVERN (96) (1:52 brug) | 43 → 1 → 4 → 1 | 23 | 15 |
| 3:15 | flytter ting i S.EAST TOWER (49), BALLROOM (59) (49:16 brug) | 1 → 43 → 76 → 68 → 69 → 70 → 59 → 55 → 56 → 49 | 16 | 15 |
| 3:16 | flytter ting i DRAGON'S LAIR (21) (21:10 skyd) | 49 → 21 | 16 | 15 |
| 3:16 | flytter ting i DRAGON'S LAIR (21) (21:11 skyd) | 21 | 16 | 15 |
| 3:16 | flytter ting i DRAGON'S LAIR (21) (21:12 skyd) | 21 | 16 | 15 |
| 3:16 | flytter ting i DRAGON'S LAIR (21) (21:13 skyd) | 21 | 16 | 15 |
| 3:17 | flytter ting i DRAGON'S LAIR (21) (21:17 skyd) | 21 | 16 | 15 |
| 3:17 | flytter ting i DRAGON'S LAIR (21) (21:18 skyd) | 21 | 16 | 15 |
| 3:17 | flytter ting i DRAGON'S HOARD (58) (58:28 brug) | 21 → 58 | 16 | 15 |
| 3:17 | flytter ting i DRAGON'S HOARD (58) (58:9 brug) | 58 | 16 | 15 |
| 3:17 | pentacle (bit 25) (58:29 brug) | 58 | 16 | 15 |
| 3:28 | ånd nr. 16 (21:0 tid) | 58 → 21 | 15 | 16 |
| 3:29 | flytter ting i STAIRWELL (24), S.EAST TOWER (65) (65:32 brug) | 21 → 49 → 24 → 65 | 15 | 16 |
| 3:30 | vej S.EAST TOWER (65) → KING'S SOLAR (18) (65:13 brug) | 65 | 15 | 16 |
| 3:31 | flytter ting i S.EAST TOWER (65) (18:6 brug) | 65 → 18 | 15 | 16 |
| 3:31 | ånd nr. 17 (18:188 skyd) | 18 | 15 | 17 |
| 3:34 | vej EAST PASSAGE (66) → N.EAST TOWER (67) (66:5 gå) | 18 → 65 → 66 | 15 | 17 |
| 3:36 | flytter ting i N.EAST TOWER (67) (67:13 brug) | 66 → 67 | 15 | 17 |
| 3:36 | flytter ting i N.EAST TOWER (67) (67:12 brug) | 67 | 15 | 17 |
| 3:46 | flytter ting i S.EAST TOWER (65) (65:24 brug) | 67 → 66 → 65 → 18 → 65 | 15 | 17 |
| 3:58 | vej S.EAST TOWER (65) → MAGISTER (73) (65:29 brug) | 65 → 66 → 67 → 72 → 68 → 76 → 68 → 69 → 70 → 71 → 65 | 15 | 17 |
| 4:03 | pentacle (bit 13) (93:5 brug) | 65 → 71 → 70 → 69 → 68 → 2 → 93 | 13 | 17 |
| 4:08 | vej N.WEST TOWER (10) → CELLAR STEPS (31); vej CELLAR STEPS (31) → N.WEST TOWER (10) (31:7 brug) | 93 → 91 → 92 → 85 → 104 → 31 | 13 | 17 |
| 4:10 | flytter ting i DUNGEON (101) (98:7 gå) | 31 → 104 → 85 → 98 → 99 → 98 → 101 | 13 | 17 |
| 4:20 | flytter ting i DUNGEON (101) (101:0 tid) | 101 | 12 | 17 |
| 4:20 | ånd nr. 18 (101:27 skyd) | 101 | 12 | 18 |
| 4:24 | ånd nr. 19 (93:188 skyd) | 101 → 98 → 87 → 86 → 91 → 93 | 12 | 19 |
| 4:33 | pentacle (bit 12) (84:11 brug) | 93 → 91 → 92 → 85 → 104 → 31 → 10 → 9 → 8 → 103 → 80 → 27 → 80 → 103 → 8 → 2 → 68 → 76 → 43 → 1 → 4 → 84 | 10 | 19 |
| 4:37 | mad eller tæller (100:40 brug) | 84 → 85 → 98 → 100 | 13 | 19 |
| 4:39 | ånd nr. 20 (84:188 skyd) | 100 → 98 → 85 → 84 | 13 | 20 |
| 4:59 | pentacle (bit 16) (96:3 brug) | 84 → 85 → 104 → 31 → 10 → 9 → 8 → 103 → 80 → 27 → 80 → 103 → 8 → 2 → 68 → 76 → 43 → 1 → 4 → 1 → 96 | 11 | 20 |
| 5:03 | mad eller tæller (100:40 brug) | 96 → 90 → 89 → 88 → 87 → 86 → 85 → 98 → 100 | 14 | 20 |
| 5:12 | ånd nr. 21 (96:188 skyd) | 100 → 98 → 87 → 86 → 91 → 89 → 90 → 96 | 14 | 21 |
| 5:22 | pentacle (bit 15) (95:3 brug) | 96 → 90 → 89 → 88 → 87 → 86 → 85 → 104 → 31 → 10 → 16 → 2 → 83 → 95 | 11 | 21 |
| 5:24 | flytter ting i N.WEST TOWER (10) (10:28 brug) | 95 → 88 → 87 → 86 → 85 → 104 → 31 → 10 | 14 | 21 |
| 5:29 | ånd nr. 22 (95:188 skyd) | 10 → 31 → 104 → 85 → 86 → 87 → 88 → 95 | 14 | 22 |
| 5:36 | pentacle (bit 14) (94:5 brug) | 95 → 88 → 87 → 86 → 85 → 104 → 31 → 10 → 9 → 8 → 103 → 80 → 27 → 94 | 12 | 22 |
| 5:37 | ånd nr. 23 (94:188 skyd) | 94 | 12 | 23 |
| 5:40 | mad eller tæller (42:192 skyd) | 94 → 87 → 86 → 85 → 104 → 31 → 10 → 9 → 8 → 103 → 81 → 14 → 35 → 36 → 37 → 42 | 12 | 23 |
| 5:42 | ånd nr. 24 (99:170 skyd) | 42 → 37 → 10 → 31 → 104 → 85 → 98 → 99 | 12 | 24 |
| 5:43 | ånd nr. 25 (100:170 skyd) | 99 → 98 → 100 | 12 | 25 |
| 5:45 | åbner døren til PENTACLE VAULT (28:3 → 29) (28:10 brug) | 100 → 98 → 85 → 104 → 31 → 10 → 28 | 12 | 25 |
| 5:46 | nøgle 3 (29:18 brug) | 28 → 29 | 12 | 25 |
| 5:54 | vej MAGISTER (73) → CAPTIVE (74) (73:17 brug) | 29 → 28 → 10 → 9 → 8 → 2 → 68 → 69 → 70 → 71 → 65 → 73 | 11 | 25 |
| 5:56 | flytter ting i S.WEST TOWER (70) (70:9 brug) | 73 → 65 → 71 → 70 → 59 → 70 | 14 | 25 |
| 6:06 | Magister ramt 42 gange ×42 (73:14 skyd) | 70 → 71 → 65 → 73 | 11 | 25 |
| 6:08 | flytter ting i S.WEST TOWER (70) (70:10 brug) | 73 → 65 → 71 → 70 → 59 → 70 | 14 | 25 |
| 6:12 | Magister død, tronen væk; Magister ramt 43 gange; ånd nr. 26 (73:14 skyd) | 70 → 71 → 65 → 73 | 14 | 26 |
| 6:13 | ud til CAPTIVE (74): vundet (73:3 gå) | 73 → 74 | 14 | 26 |
