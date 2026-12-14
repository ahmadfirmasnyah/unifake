# id_ID — provenance

## Person names

Pools: `person/{first,middle,last}_{male,female}.txt`

| Pool | Attested (CC0) | Constructed | Total |
|---|---:|---:|---:|
| first_male | 794 | 2,206 | 3,000 |
| middle_male | 794 | 2,206 | 3,000 |
| last_male | 787 | 2,213 | 3,000 |
| first_female | 713 | 2,287 | 3,000 |
| middle_female | 713 | 2,287 | 3,000 |
| last_female | 786 | 2,214 | 3,000 |
| **Total** | **4,587** | **13,413** | **18,000** |

All 18,000 entries are unique across pools (case-insensitive),
matching the en_US pool sizes exactly.
Unique capacity: **3,000 male / 3,000 female** people per
disjoint batch.

The attested portion is the original 4,587 CC0 names, kept in
their original pools. The constructed portion (13,413 names,
added 2026-12-14) is pattern-generated plausible Indonesian
names for faker use — **not attested census names**; see
"Constructed expansion" below. A small number of constructed
entries are well-known clan/suku/family names taken from the
element lists (e.g. Batak and Minangkabau clan names that were
not already in the attested pools); the rest are novel
combinations of authentic naming elements.

### Attested sources (retrieved 2026-12-14)

1. **Hugging Face dataset `ibahasa/indonesian-proper-nouns`**,
   `person_names` config, revision
   `c16026119cf492a404833b62c8177961728cfc1f`.
   - URL: https://huggingface.co/datasets/ibahasa/indonesian-proper-nouns
   - License: **CC0 1.0** (dataset card and Hub tag
     `license:cc0-1.0`, verified 2026-12-14).
   - Content used: 5,025 rows — 3,020 given names
     (`orang:nama-depan`), 1,990 family names
     (`orang:nama-keluarga`), 15 manually curated names
     (`orang:kurasi-manual`) — each ranked by `n_pemakai`, the
     number of Wikidata entities carrying the name. The dataset
     itself was built from Wikidata SPARQL queries (fetched by its
     author on 2026-07-29) filtered to Indonesia.
2. **Wikidata** (https://query.wikidata.org), structured data
   under **CC0**. Three SPARQL queries run 2026-12-14:
   - Indonesian citizens (`P27` = Q252) counted by given name
     (`P735`) and sex/gender (`P21` = Q6581097 male /
     Q6581072 female): 3,358 rows, 3,165 distinct name labels.
     This is the primary gender evidence and adds given names
     the HF list missed.
   - `instance of` (`P31`) types of those given-name items:
     3,530 rows. Male given name = Q12308941, female given name
     = Q11879590, unisex given name = Q3409032.
   - Exact Indonesian/English label lookup for the 86 candidate
     names with no Indonesian-bearer row: 1,842 rows.

### Attested transformations

Candidate given names = HF given + HF manual + bearer-only
labels (3,251 total). Then:

- **Clean filter**: single token, ASCII alphabetic, length ≥ 2.
  Excluded 159 candidates (multi-word names such as
  `Ida Bagus` / `Abdul Hadi`, initials such as `A.`, hyphenated
  and diacritic forms such as `Abd al-Qadir`, `José`). These are
  genuine names; they are excluded only to keep pools
  single-token, matching the en_US layout. Two all-lowercase
  entries were capitalised (`mahidin` → `Mahidin`,
  `kenzo` → `Kenzo`).
- **Gender assignment** (Indonesian usage first):
  1. If ≥ 75% of Indonesian Wikidata bearers are one sex, the
     name belongs to that gender.
  2. Otherwise, if Wikidata classifies the name item as male
     given name only, or female given name only, use that.
  3. Otherwise (both, unisex-only, or unclassified) the name is
     excluded — 78 names, including genuinely unisex Indonesian
     names such as `Dwi`, `Nur`, `Tri`, `Rizki`.
  Where bearer evidence and P31 classification disagreed
  (67 names), Indonesian bearer usage won, because a name's
  gender association in Indonesia can differ from elsewhere.
  Result: 1,588 male / 1,426 female given names (of which
  bearer-only additions: 110 male / 59 female; manually curated
  HF rows kept: 1 male / 2 female — `Erhan`, `Huda`, `Jannah` —
  the other 12 had no gender evidence in the sources and were
  not hand-classified).
- **First/middle split**: each gender's given names ranked by
  Indonesian bearer count (then HF `n_pemakai`, then name);
  top half → first pool, bottom half → middle pool. Disjoint
  by construction. Indonesian naming does not universally use
  a middle name; this split is a faker adaptation, like the
  en_US rank split.
- **Family names**: from the 1,990 HF family names, the clean
  filter excluded 40 (multi-word/diacritic forms such as
  `Da Silva`, `van der Sloot`, `Gonçalves`) and 377 were
  excluded because they already appear in a given-name pool
  (e.g. `Dewi`, `Putri`, `Adam`), keeping all six pools
  disjoint. 1,573 remained.
- **Last male/female split**: Indonesian family names are
  gender-neutral (and many Indonesians have no hereditary
  family name at all); the split into two disjoint pools is a
  faker adaptation to keep the file layout and disjointness
  guarantee. Strongly gender-marked forms were placed in the
  matching pool — male markers `-wan`, `-putra`, `-yanto`
  (34 names, e.g. `Kurniawan`, `Saputra`); female markers
  `-wati`, `-wanti`, `-ningrum`, `-ningtyas`, `-putri`,
  `-dewi`, `-yanti` (44 names, e.g. `Rahmawati`, `Putri` —
  note `Putri`/`Dewi` themselves landed in given pools, so
  these are suffixed forms). Remaining neutral names were
  dealt alternately by rank (`n_pemakai`) to balance pool
  sizes and popularity: 787 last_male / 786 last_female.
- Pools are sorted alphabetically (case-insensitive), UTF-8,
  one name per line.

### Constructed expansion (2026-12-14)

No clean public dataset provides 18,000 disjoint Indonesian
person-name entries, so each pool was topped up to exactly
3,000 with constructed names built combinatorially from
authentic Indonesian naming elements and patterns. Constructed
names are plausible-pattern-generated for faker use; they are
not attested census names and carry no frequency claim.
Generation was deterministic (fixed seed), with a global
used-set seeded from all 4,587 attested names so constructed
names cannot collide with attested names or each other across
any of the six pools.

Method summary by family (element lists are summarised, not
exhaustive):

- **Javanese/Sanskrit male**: bound prefixes (`Su-`, `Tri-`,
  `Eka-`, `Dwi-`, `Adi-`, `Ari-`, `Pra-`, `Wi-`, `Panca-`,
  `Sapta-`, `Hasta-`, `Nawa-`, `Dasa-`, plus `-r` prefixes
  `Her-`/`Nur-`/`Pur-`/`Sur-`/`Mar-`/`Kar-`/`War-`/`Dar-`/
  `Har-`/`Win-`/`Kus-`) × roots (`-har-`, `-kar-`, `-mar-`,
  `-nar-`, `-par-`, `-sar-`, `-tar-`, `-war-`, `-dar-`,
  `-gar-`, `-jar-`, `-lar-`, `-di-`, `-gi-`, `-ji-`, `-ki-`,
  `-li-`, `-mi-`, `-ni-`, `-pi-`, `-ri-`, `-si-`, `-ti-`,
  `-wi-`, `-yi-`, `-dian-`, `-rian-`, `-tian-`, `-wian-`) ×
  endings (`-to`, `-no`, `-di`, `-wan`, `-man`, `-min`,
  `-jo`, `-yo`, `-yanto`, `-wanto`, `-santo`, `-manto`,
  `-yono`, `-wono`, `-sono`, `-mono`, `-yadi`, `-wadi`,
  `-sadi`, `-madi`, `-yarto`, `-warto`, `-sarto`, `-marto`,
  `-yardi`, `-wardi`, `-sardi`, `-mardi`); compound stems
  (`Adi`, `Aji`, `Arya`, `Bayu`, `Bima`, `Candra`, `Hadi`,
  `Hendra`, `Heru`, `Indra`, `Krisna`, `Kurnia`, `Mahesa`,
  `Nugraha`, `Pandu`, `Raka`, `Rama`, `Rangga`, `Satria`,
  `Setya`, `Surya`, `Tri`, `Wahyu`, `Wisnu`, `Yoga`, `Yudha`,
  `Angga`, `Ardi`, `Ari`, `Joko`, `Bejo`, `Mulyo`, `Waluyo`,
  `Raharjo`, `Sudarjo`, `Sunarjo`, `Winarto`, `Winardi`,
  `Sugiarto`, `Budiarto`, `Aditya`, `Bimo`, `Cakra`,
  `Dharma`, `Fajri`, `Setyawan`, `Suryawan`, `Triyanto`,
  `Wahyudi`, `Bramanto`, `Bramanta`, `Dharmadi`, `Ekajaya`,
  etc.) × male second elements (`-putra`, `-wan`, `-wanto`,
  `-yanto`, `-santo`, `-manto`, `-yono`, `-wono`, `-sono`,
  `-mono`, `-yadi`, `-wadi`, `-sadi`, `-madi`, `-yarto`,
  `-warto`, `-sarto`, `-marto`, `-yardi`, `-wardi`,
  `-sardi`, `-mardi`, `-pratama`, `-pradana`, `-nugraha`,
  `-nugroho`, `-prasetyo`, `-purnomo`, `-rahardjo`,
  `-suryanto`, `-triyono`, `-wicaksana`, `-wicaksono`,
  `-hartono`, `-santoso`, `-wijaya`, `-setiawan`, `-saputra`,
  `-kusumo`, `-kusuma`, `-negoro`, `-nagara`, `-atmojo`,
  `-atmaja`, `-broto`, `-brata`, `-diningrat`, `-pangestu`,
  `-raharjo`); short traditional forms (root × `-to`/`-no`/
  `-di`/`-wan`/`-man`/`-min`/`-jo`/`-yo`, e.g. `Harto`,
  `Karno`, `Mardi`, `Dito` style).
- **Javanese/Sanskrit female**: stems (`Ani`, `Ayu`, `Citra`,
  `Dewi`, `Dina`, `Eka`, `Fitri`, `Hani`, `Kartika`,
  `Lestari`, `Maya`, `Mega`, `Mira`, `Nia`, `Novi`, `Putri`,
  `Ratna`, `Rina`, `Rini`, `Risa`, `Rizka`, `Sari`, `Sinta`,
  `Sri`, `Tari`, `Tia`, `Tina`, `Tri`, `Tuti`, `Umi`, `Vita`,
  `Yani`, `Yanti`, `Yuni`, `Amelia`, `Anisa`, `Annisa`,
  `Aulia`, `Cantika`, `Desi`, `Diana`, `Dini`, `Dita`,
  `Diva`, `Dwi`, `Ela`, `Adelia`, `Adelina`, `Adeline`,
  `Adelita`, `Adinda`, `Adriana`, `Adriani`, `Adriyanti`,
  `Afina`, `Agatha`, `Aisha`, `Aisya`, etc.) × female endings
  (`-wati`, `-yanti`, `-wanti`, `-ningsih`, `-ningrum`,
  `-ningtyas`, `-rahayu`, `-sari`, `-dewi`, `-putri`,
  `-lestari`, `-handayani`, `-puspita`, `-anggraini`,
  `-permata`, `-maharani`, `-pratiwi`, `-susanti`, `-hartini`,
  `-kartini`, `-martini`, `-sartini`, `-wartini`, `-hartati`,
  `-kartati`, `-martati`, `-sartati`, `-wartati`, `-haryanti`,
  `-karyanti`, `-maryanti`, `-saryanti`, `-waryanti`,
  `-haryati`, `-karyati`, `-maryati`, `-saryati`, `-waryati`,
  `-harwati`, `-karwati`, `-marwati`, `-sarwati`, `-warwati`,
  `-harsih`, `-karsih`, `-marsih`, `-sarsih`, `-warsih`,
  `-ani`, `-yani`, `-ati`, `-yati`, `-anti`, `-asih`, `-ayu`,
  `-ari`); consonant stems (`Endang`, `Indah`, `Intan`,
  `Sekar`, `Wulan`, `Diah`, `Dian`) × vowel-initial endings
  (`-astuti`, `-ani`, `-ati`, `-anti`, `-asih`, `-arum`,
  `-ayu`, `-ari`, `-inah`, `-inem`, `-iyem`, `-iyah`,
  `-ikem`); traditional stems (`Pai-`, `Tuki-`, `Kari-`,
  `Wari-`, `Sari-`, `Mari-`, `Hari-`, `Dari-`, `Puri-`,
  `Nuri-`, `Suri-`, `Muli-`, `Riyi-`, `Priyi-`, `Heryi-`,
  `Daryi-`, `Nuryi-`, `Puryi-`, `Wuryi-`, `Saryi-`, `Karyi-`,
  `Maryi-`, `Haryi-`, `Waryi-`) × traditional endings
  (`-nah`, `-nem`, `-yem`, `-yah`, `-kem`, `-sih`, `-rum`,
  `-tyas`, and the female endings above); short forms
  (stem × `-ani`/`-yani`/`-ati`/`-yati`/`-anti`/`-asih`/
  `-ayu`/`-ari`).
- **Arabic-Indonesian male**: bound prefixes (`Nur-`,
  `Abdul-`, `Saiful-`, `Saipul-`, `Khoirul-`, `Khairul-`,
  `Chairul-`, `Zainul-`, `Zainal-`, `Amirul-`, `Nasrul-`,
  `Hasrul-`, `Azrul-`, `Fahrul-`, `Syamsul-`, `Samsul-`,
  `Bahrul-`, `Nahrul-`) and vowel-ending stems (`Rizki`,
  `Rizky`, `Fadli`, `Fadhli`, `Bakri`, `Basri`, `Fahmi`,
  `Fikri`, `Ghazali`, `Habibi`, `Hilmi`, `Lutfi`, `Mahdi`,
  `Maulana`, `Mustafa`, `Mustofa`, `Najmi`, `Nawawi`,
  `Nurhadi`, `Nurwahyu`, `Rahmadi`, `Ramadhani`, `Ramli`,
  `Reza`, `Ridha`, `Ridho`, `Rifai`, `Rifki`, `Rifqi`,
  `Rinaldi`, `Riyandi`, `Riyanto`, `Riyadi`, `Riyono`, plus
  `Muhammad`/`Mohammad`/`Muhamad`/`Mohamad`/`Ahmad`/
  `Achmad`/`Ahmat` with short bound elements only) × elements
  (`-hidayat`, `-rahman`, `-rahim`, `-fauzi`, `-akbar`,
  `-hakim`, `-syah`, `-din`, `-ullah`, `-aziz`, `-karim`,
  `-latif`, `-malik`, `-nasir`, `-rashid`, `-salim`, `-wahab`,
  `-wahid`, `-yusuf`, `-zain`, `-amin`, `-anwar`, `-arif`,
  `-azhar`, `-bakri`, `-basri`, `-fadli`, `-fahmi`, `-falah`,
  `-farhan`, `-fathur`, `-fauzan`, `-fikri`, `-firman`,
  `-ghazali`, `-habibi`, `-hafiz`, `-haikal`, `-hamzah`,
  `-hanif`, `-haris`, `-hasan`, `-hilmi`, `-husain`,
  `-ibrahim`, `-idris`, `-ihsan`, `-ikhsan`, `-ilham`,
  `-imam`, `-iqbal`, `-irfan`, `-ismail`, `-izzat`, `-jafar`,
  `-jalal`, `-jamal`, `-kamil`, `-khalid`, `-khalil`,
  `-lukman`, `-lutfi`, `-mahdi`, `-mahmud`, `-mansur`,
  `-maruf`, `-maulana`, `-maulid`, `-miftah`, `-muhamad`,
  `-mukhlis`, `-mukhtar`, `-munir`, `-mursal`, `-mustafa`,
  `-mustofa`, `-nabhan`, `-nabil`, `-nadim`, `-nafis`,
  `-najib`, `-najmi`, `-nasrul`, `-nawawi`, `-nazar`,
  `-nizar`, `-nurdin`, `-nurhadi`, `-nurhakim`, `-nurhasan`,
  `-nurhidayat`, `-nuriman`, `-nurislam`, `-nurkholis`,
  `-nurmansyah`, `-nurrahman`, `-nurrasyid`, `-nursalam`,
  `-nursyah`, `-nurwahid`, `-nurwahyu`, `-nuryadin`,
  `-nurzaman`, `-qomar`, `-qosim`, `-rafif`, `-rafiq`,
  `-rahmadi`, `-rahmat`, `-raihan`, `-rais`, `-rajab`,
  `-ramadhan`, `-ramadhani`, `-ramli`, `-rasid`, `-rasyid`,
  `-rauf`, `-rayhan`, `-reza`, `-ridha`, `-ridho`, `-ridwan`,
  `-rifai`, `-rifki`, `-rifqi`, `-rijal`, `-rinaldi`,
  `-risman`, `-riswan`, `-riwan`, `-riyan`, `-riyandi`,
  `-riyanto`, `-riyadi`, `-riyawan`, `-riyono`, `-umar`,
  `-usman`, `-utsman`, `-uzair`, `-ubaydullah`, `-hamdan`,
  `-hamdani`, `-hamdi`, `-hamdun`, `-hamid`, `-hamidi`,
  `-hamidun`, `-hamidullah`, `-hamidurrahman`).
- **Arabic-Indonesian female**: `Nur-`/`Siti-`/`Nurul-` ×
  elements (`-aini`, `-aisyah`, `-amalia`, `-azizah`,
  `-fadhilah`, `-fitri`, `-halimah`, `-hamidah`, `-hasanah`,
  `-hidayah`, `-hikmah`, `-indah`, `-janah`, `-khasanah`,
  `-laila`, `-latifah`, `-maulida`, `-qomariah`, `-ramadhani`,
  `-sakinah`, `-syifa`, `-tania`, `-ulfa`, `-ulfah`,
  `-ulfiah`, `-aminah`, `-fatimah`, `-khadijah`, `-maryam`,
  `-zahra`, `-nadia`, `-salma`, `-sabrina`, `-safira`,
  `-nabila`, `-nabilla`, `-nazwa`, `-nazla`, `-humaira`,
  `-khumaira`, `-azra`, `-azkia`, `-azkiya`, `-rahma`,
  `-rahmah`); stems (`Zahra`, `Nadia`, `Salma`, `Sabrina`,
  `Safira`, `Syifa`, `Nabila`, `Nabilla`, `Nazwa`, `Nazla`,
  `Humaira`, `Khumaira`, `Azra`, `Azkia`, `Azkiya`, `Rahma`)
  × the Javanese female endings above (Arabic stem +
  Javanese suffix is a common Indonesian pattern, cf.
  `Rahmawati`, `Fatmawati`, `Nurhayati`).
- **Sundanese**: male bound stems (`Saep-`, `Aep-`, `Usep-`,
  `Encep-`, `Cecep-`, `Asep-`) × vowel-initial and
  `p`-cluster elements (`-udin`, `-ulloh`, `-ana`, `-ani`,
  `-awan`, `-akbar`, `-amin`, `-anwar`, `-arif`, `-azhar`,
  `-ibrahim`, `-idris`, `-ihsan`, `-ikhsan`, `-ilham`,
  `-imam`, `-iqbal`, `-irfan`, `-ismail`, `-izzat`, `-umar`,
  `-usman`, `-utsman`, `-uzair`, and for `Saep-`/`Aep-`/
  `Usep-` also `-rahman` … `-riyono`, `-latif`, `-lukman`,
  `-lutfi`, `-mahdi` … `-nurzaman`, `-salim`, `-syah`,
  `-taufik`, `-taufiq`, `-tauhid`, `-taupik`, `-taupiq`
  style elements); female stems (`Nani`, `Nita`, `Tita`,
  `Teti`, `Tati`, `Yati`, `Yeti`) × female endings and
  consonant stems (`Neneng`, `Eneng`, `Nining`, `Euis`,
  `Imas`, `Iis`, `Iim`, `Iin`) × vowel-initial endings;
  short standalone Sundanese names (`Asep`, `Dede`, `Encep`,
  `Cecep`, `Ujang`, `Dadang`, `Dadan`, `Engkus`, `Ajang`,
  `Tatang`, `Usep`, `Enjang`, `Odang`, `Undang`, `Yayat`,
  `Entis`, `Jajang`, `Engkos`, `Oman`, `Oding`, `Udin`,
  `Nana`, `Yaya`, `Aos`, `Endang`, `Saep`, `Aep`; female
  `Neneng`, `Eneng`, `Nining`, `Nani`, `Nita`, `Tita`,
  `Teti`, `Tati`, `Yati`, `Yeti`, `Euis`, `Imas`, `Iis`,
  `Iim`, `Iin`) where not already attested.
- **Balinese**: birth-order names (`Wayan`, `Made`, `Nyoman`,
  `Ketut`, `Gede`, `Putu`, `Kadek`, `Komang`, `Gusti`,
  `Agung`, `Ngurah`, `Bagus`; female pools use only the
  unisex subset `Wayan`/`Made`/`Nyoman`/`Ketut`/`Putu`/
  `Kadek`/`Komang`/`Gusti`) standalone and × second elements
  (male `-dirta`, `-ardika`, `-artama`, `-astika`, `-atmaja`,
  `-bagia`, `-bawa`, `-brata`, `-dana`, `-darma`, `-darta`,
  `-diartha`, `-diasa`, `-dibya`, `-diharta`, `-dijaya`,
  `-dikerta`, `-dilaksana`, `-dimara`, `-dimarta`,
  `-dinatha`, `-diarta`, `-guna`, `-gunawan`, `-gunarto`,
  `-gunadi`; female `-wati`, `-yanti`, `-wanti`, `-ningsih`,
  `-ningrum`, `-ningtyas`, `-rahayu`, `-sari`, `-dewi`,
  `-putri`, `-lestari`, `-handayani`, `-puspita`, `-permata`,
  `-maharani`, `-pratiwi`, `-susanti`); `Su-`/`Wi-`/`Pra-`/
  `Adi-`/`Ari-` × mids (`-di-`, `-da-`, `-ba-`, `-ga-`,
  `-ja-`, `-ka-`, `-la-`, `-ma-`, `-na-`, `-pa-`, `-ra-`,
  `-sa-`, `-ta-`, `-wa-`, `-ya-`) × endings (male `-rta`,
  `-rtha`, `-rma`, `-rna`, `-rsa`, `-rwa`, `-rya`, `-rda`,
  `-rga`, `-rja`, `-rka`, `-rla`, `-rpa`, `-dika`, `-tama`,
  `-tika`, `-maja`, `-gia`, `-ata`, `-artha`, `-asa`, `-bya`,
  `-harta`, `-jaya`, `-kerta`, `-laksana`, `-mara`, `-marta`,
  `-natha`, `-guna`, `-gunawan`, `-gunarto`, `-gunadi`;
  female the Javanese female endings above).
- **Batak family names** (last pools, neutral split):
  well-known clan names (`Siregar`, `Nasution`, `Harahap`,
  `Lubis`, `Ritonga`, `Hasibuan`, `Dalimunthe`, `Tanjung`,
  `Batubara`, `Rambe`, `Pulungan`, `Matondang`, `Rangkuti`,
  `Daulay`, `Pohan`, `Pane`, `Simanjuntak`, `Hutagalung`,
  `Panjaitan`, `Sihombing`, `Manurung`, `Tambunan`,
  `Pardede`, `Hutapea`, `Hutabarat`, `Siahaan`,
  `Simatupang`, `Sirait`, `Sinaga`, `Situmorang`, `Sitorus`,
  `Pangaribuan`, `Nainggolan`, `Napitupulu`, `Hutahaean`,
  `Pasaribu`, `Sitompul`, `Simbolon`, `Sinurat`, `Siburian`,
  `Marbun`, `Tobing`, `Aritonang`, `Sitanggang`, `Manullang`,
  `Sigalingging`, `Sihotang`, `Simamora`, `Rajagukguk`,
  `Samosir`, `Silalahi`, `Sidabutar`, `Simarmata`, `Gultom`,
  `Tampubolon`, `Sitohang`, `Hutajulu`, `Pardosi`,
  `Pakpahan`, `Sormin`, `Manik`, `Saragih`, `Purba`,
  `Damanik`, `Girsang`, `Haloho`, `Tamba`, `Sipayung`,
  `Malau`, `Munthe`, `Ginting`, `Tarigan`, `Sembiring`,
  `Peranginangin`, `Pinem`, `Karo`, `Kaban`, `Barus`,
  `Gurusinga`, `Surbakti`, `Bangun`, `Sitepu`, `Brahmana`,
  `Sebayang`, `Colia`, `Depari`, `Pelawi`, `Sinulingga`,
  `Tekang`, `Milala`, `Berutu`, `Tumangger`, `Cibro`,
  `Padang`, `Solin`, `Bancin`, `Lingga`, `Kudadiri`, `Sambo`,
  `Capah`, `Gajah`) where not already attested, plus
  clan-style variants formed by swapping the clan prefix
  (`Si-`, `Hu-`, `Na-`, `Ma-`, `Pa-`, `Lu-`, `Ta-`, `Sa-`,
  `Ra-`, `Da-`, `Ga-`, `Ja-`, `Ka-`, `La-`, `Wa-`, `Ya-`,
  `Ari-`, `Lum-`, `Mar-`, `Par-`, `Rang-`, `Sam-`, `Sem-`,
  `Sur-`, `Tam-`, `Tum-`, `Gul-`, `Gir-`, `Mun-`, `Ban-`,
  `Bar-`, `Ber-`, `Bra-`, `Ci-`, `Co-`, `De-`, `Gu-`, `Ha-`,
  `Ku-`, `Li-`, `Mi-`, `Pe-`, `Pi-`, `Po-`, `Pu-`, `Pur-`,
  `Ram-`, `Ri-`, `Se-`, `So-`, `Sor-`, `Te-`, `To-`, `Tu-`,
  `Pak-`, `Dal-`, `Per-`, `Seb-`, `Sin-`, `Sit-`, `Sim-`,
  `Hut-`, `Man-`, `Pan-`, `Sar-`, `Tar-`, `Gin-`, `Lin-`,
  `Pad-`, `Kud-`, `Raj-`, `Sil-`, `Sid-`, `Gur-`) over the
  remainder of a real clan name (remainder ≥ 4 letters,
  result ≥ 7 letters).
- **Minangkabau suku names** (last pools, neutral split):
  well-known suku names (`Chaniago`, `Piliang`, `Koto`,
  `Tanjung`, `Sikumbang`, `Guci`, `Jambak`, `Pisang`,
  `Melayu`, `Bodi`, `Caniago`, `Simabur`, `Kutianyir`,
  `Bendang`, `Payobadar`, `Dalimo`, `Kampai`, `Panai`,
  `Singkuang`, `Panyalai`, `Salayo`, `Tanjuang`,
  `Mandailing`, `Lubuak`) where not already attested, plus
  suku-style variants by prefix swap (`Cha-`, `Pi-`, `Ko-`,
  `Tan-`, `Si-`, `Gu-`, `Jam-`, `Me-`, `Bo-`, `Ca-`, `Ku-`,
  `Ben-`, `Pa-`, `Da-`, `Kam-`, `Sing-`, `Pan-`, `Sal-`,
  `Man-`, `Lu-`, `Bu-`, `Li-`, `Mo-`, `Pai-`, `Nai-`, `Ya-`,
  `Lai-`, `La-`, `Yo-`, `Dai-`, `Ling-`) over the remainder
  of a real suku name (remainder ≥ 4, result ≥ 6).
- **Chinese-Indonesian surnames** (last pools): stems
  (`Tanu`, `Hadi`, `Wi`, `Gu`, `Har`, `Lim`, `Sa`, `Tan`,
  `Oe`, `Lie`, `Tjie`, `Tjan`, `Tjoe`, `Tjo`, `Tja`, `Tji`,
  `Tju`, `Tje`, `Budi`, `Candra`, `Hendra`, `Heru`, `Indra`,
  `Krisna`, `Kurnia`, `Mahesa`, `Nugraha`, `Pandu`, `Raka`,
  `Rama`, `Rangga`, `Satria`, `Setya`, `Surya`, `Tri`,
  `Wahyu`, `Wibowo`, `Wisnu`, `Yoga`, `Yudha`, `Dwi`,
  `Catur`, `Panca`, `Sapta`, `Hasta`, `Nawa`, `Dasa`, `Su`,
  `Pra`, `Kus`, `Sri`) × surname elements (`-wijaya`,
  `-jaya`, `-harja`, `-harjo`, `-harto`, `-hartono`,
  `-wibowo`, `-wibawa`, `-wibisono`, `-santoso`, `-kusuma`,
  `-nagara`, `-diningrat`, `-pangestu`, `-raharjo`,
  `-pradana`, `-nugraha`, `-nugroho`, `-prasetyo`,
  `-purnomo`, `-rahardjo`; male pool also `-kusumo`,
  `-negoro`, `-atmojo`, `-atmaja`, `-broto`, `-brata`,
  `-pratama`, `-suryanto`, `-triyono`, `-wicaksana`,
  `-wicaksono`, `-hartawan`, `-putra`, `-saputra`,
  `-setiawan`; female pool also `-wati`, `-yanti`, `-wanti`,
  `-ningsih`, `-ningrum`, `-ningtyas`, `-rahayu`, `-sari`,
  `-dewi`, `-putri`, `-lestari`, `-handayani`, `-puspita`,
  `-permata`, `-maharani`, `-pratiwi`, `-susanti`), plus
  well-known forms (`Wijaya`, `Halim`, `Santoso`, `Gunawan`,
  `Hartono`, `Salim`, `Tanuwijaya`, `Tanujaya`, `Tanuharja`,
  `Tanuharjo`, `Tanuharto`, `Tanuhartono`, `Tanuhartawan`,
  `Hadiwijaya`, `Hadijaya`, `Hadiharja`, `Hadiharjo`,
  `Hadiharto`, `Hadihartono`, `Hadihartawan`) where not
  already attested.
- **Christian / East-Indonesian**: male stems (`Yosua`,
  `Yosia`, `Kristo`, `Fransisko`, `Fransisco`, `Stefano`,
  `Stevano`, `Petro`, `Paulo`, `Andreo`, `Luka`, `Toma`,
  `Yuda`, `Barnaba`, `Tito`, `Simo`) × male second elements;
  female stems (`Yohana`, `Yosia`, `Petra`, `Paula`,
  `Andrea`, `Stevana`, `Fransiska`, `Kristina`, `Kristiana`,
  `Kristiani`, `Kristianti`, `Kristia`, `Maria`, `Mariana`,
  `Mariani`, `Marianti`) × female endings; Moluccan/NTT/
  Papuan-style prefixes (`Manu-`, `Patti-`, `Tuhu-`, `Sopa-`,
  `Latu-`, `Watti-`, `Nan-`, `Pelu-`, `Sou-`, `Lesi-`,
  `Maka-`, `Ruhu-`, `Salhu-`, `Sahu-`, `Tita-`, `Lado-`,
  `Benu-`, `Foeh-`, `Here-`, `Lodo-`, `Nalle-`, `Ndaumanu-`,
  `Oematan-`, `Pah-`, `Ratu-`, `Rihi-`, `Rohi-`, `Sabuna-`,
  `Saban-`, `Saku-`, `Salle-`, `Sanam-`, `Sanu-`, `Sao-`,
  `Sari-`, `Saru-`, `Wenda-`, `Tabuni-`, `Murib-`, `Kogoya-`,
  `Enumbi-`, `Gire-`, `Logo-`, `Magai-`, `Maga-`, `Magal-`,
  `Magan-`, `Magao-`, `Magap-`, `Magar-`, `Magas-`, `Magat-`,
  `Magau-`, `Magaw-`, `Magay-`, `Magaz-`) × East endings
  (`-putty`, `-nama`, `-teru`, `-cua`, `-papua`, `-mena`,
  `-sina`, `-lohy`, `-pessy`, `-hoka`, `-lolo`, `-tita`,
  `-lesin`, `-reka`, `-ley`, `-lei`, `-helu`, `-lawa`, plus
  gender-appropriate Javanese second elements/endings),
  plus well-known forms (`Manuputty`, `Pattinama`,
  `Tuhuteru`, `Sopacua`, `Latupapua`, `Wattimena`,
  `Pattiasina`, `Nanlohy`, `Pelupessy`, `Souhoka`,
  `Lesilolo`, `Makatita`, `Ruhulesin`, `Salhuteru`,
  `Sahureka`, `Titaley`, `Titalei`, `Titahelu`,
  `Titahalawa`, `Wenda`, `Tabuni`, `Murib`, `Kogoya`,
  `Enumbi`, `Gire`, `Logo`, `Magai`) where not already
  attested.
- **Other family styles** (last pools): Bugis/Makassar and
  Papuan prefixes (`Makka-`, `Baso-`, `Baco-`, `Bau-`,
  `Becce-`, `Beddu-`, `Besse-`, `Wenda-`, `Tabuni-`,
  `Murib-`, `Kogoya-`, `Enumbi-`, `Gire-`, `Logo-`,
  `Magai-`) and Dayak-region prefixes (`Banjar-`, `Kutai-`,
  `Berau-`, `Bulungan-`, `Tidung-`, `Tunjung-`, `Benuaq-`,
  `Bahau-`, `Kayan-`, `Kenyah-`, `Punan-`, `Danum-`,
  `Ngaju-`, `Maanyan-`, `Lawangan-`, `Bakumpai-`) ×
  gender-appropriate second elements/endings. Noble/religious
  titles (`Teuku`, `Cut`, `Daeng`, `Andi`, `Datuk`, `Tengku`,
  `Haji`, `Ustadz`, etc.) were deliberately not used as
  name elements.

Filters applied to every constructed candidate: single-token
ASCII alphabetic, length 4–15 (short standalone element-list
names may be shorter), no double vowels (`aa`/`ee`/`ii`/`oo`/
`uu`), no triple vowels, only Indonesian-plausible vowel
sequences and consonant clusters (no triple consonants except
`ngg`/`ngr`/`ngl` as in `Anggraini`), no exact repeated
halves, and an offensive-word substring blocklist. Gender
markers were kept gender-appropriate: male pools take
`-putra`/`-wan`/`-wanto`/`-yanto`/`-santo`/`-manto` style
endings, female pools take `-wati`/`-yanti`/`-ningsih`/
`-astuti`/`-rahayu`/`-putri`/`-dewi` style endings, and
neutral family styles (Batak, Minangkabau) were split across
the two last pools. Lengths vary (constructed names are
mostly 6–13 letters, with short traditional forms down to
4–5 letters in the given-name pools).

Constructed counts by family and pool:

| Pool | Constructed breakdown |
|---|---|
| first_male | short 120, Javanese traditional 500, Javanese compound 450, Arabic-Indonesian 380, Sundanese 80, Balinese 300, Christian/East 376 |
| middle_male | Javanese compound 550, Arabic-Indonesian 330, short 79, Javanese traditional 541, Balinese 300, Sundanese 60, Christian/East 346 |
| last_male | Javanese family 450, Batak 550, Chinese-Indonesian 250, Minangkabau 120, East 350, Balinese 200, other family 150, Javanese traditional 143 |
| first_female | short 150, Javanese 800, Arabic-Indonesian 250, Sundanese 150, Balinese 350, Christian/East 350, East 237 |
| middle_female | short 26, Javanese 931, Arabic-Indonesian 200, Sundanese 150, Balinese 350, Christian/East 215, East 411, Javanese/Balinese compound 4 |
| last_female | Javanese family 863, Batak 450, Chinese-Indonesian 200, Minangkabau 120, East 300, Balinese 150, Arabic-Indonesian 37, other family 94 |


### Caveats

- Wikidata coverage is biased toward notable people, not a
  census: `n_pemakai` and bearer counts measure Wikidata
  presence, not how common a name is in Indonesia. Common but
  unremarkable names may be absent; some included names are
  rare. Names genuinely used in Indonesia are kept regardless
  of origin (Arabic, Sanskrit, Chinese-Indonesian, Batak,
  Balinese, Dutch, Western, etc.), following the source
  dataset's stated policy.
- Gender evidence for names with a single Indonesian bearer is
  weak by construction; the 75% rule plus P31 fallback is a
  documented heuristic, not ground truth for every name.
- ASCII-only pools omit genuine diacritic/multi-word names.
- Constructed names (13,413 of 18,000) are plausible-pattern
  generations for faker use, not attested census names; some
  combinations may coincide with real people's names by
  chance, and some may read as uncommon or regionally marked.
  They should not be cited as evidence that a name is used in
  Indonesia.

### Verification

Independent script over the six files (2026-12-14, after the
constructed expansion): each pool exactly 3,000 names, 18,000
entries total, 18,000 unique case-insensitive, all 15 pairwise
pool overlaps = 0, no blank lines, no duplicates within a
file, every entry single-token ASCII alphabetic length ≥ 2,
sorted case-insensitively, and all 4,587 attested CC0 names
still present in their original pools. Unique capacity is
therefore 3,000 per gender. In-repo: `cargo xtask
validate-data` re-proves counts, uniqueness, disjointness,
and sync once the locale is registered.
