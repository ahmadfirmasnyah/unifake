# de_DE — provenance

## Person names

Pools: `person/{first,middle,last}_{male,female}.txt`,
3,000 names each, 18,000 total, all unique across pools
(case-insensitive), sorted, single-token ASCII alphabetic.
Unique capacity: **3,000 male / 3,000 female** people per
disjoint batch.

### Method — constructed, not attested

These pools are **constructed from authentic German name
elements for faker use. They are not census data, not a
registry extract, and not an attested name dataset.** No
external dataset was copied; the starting point was
well-known German names and naming patterns, expanded
combinatorially to reach 3,000 entries per pool while
keeping every entry plausible to a German speaker. Many
entries are genuine common names; many others are novel
but regularly formed combinations that may be rare or
unattested as given names/surnames. Do not cite these
pools as evidence that a name is in use in Germany.

Element summary:

- **Given-name base**: well-known traditional and modern
  names used in Germany (e.g. Hans, Peter, Michael, Thomas,
  Andreas, Stefan, Markus, Christian, Daniel, Alexander,
  Maximilian, Lukas, Jonas, Felix, Paul, Noah, Liam, Finn,
  Leon, Luca, Matteo, Emil, Theo; Anna, Maria, Julia, Sarah,
  Laura, Lena, Hannah, Emma, Mia, Sophie, Marie, Leonie,
  Emilia, Lina, Ella, Clara, Frieda, Ida, Charlotte, Luise).
- **Compound given names**: the traditional German double-name
  pattern written as one token with only the first element
  capitalised (Karlheinz, Hanspeter, Klausdieter, Annemarie,
  Anneliese, Hannelore, Rosemarie, Marieluise).
- **Germanic dithematic formation**: historical first elements
  (Adal-, Adel-, Alb-, Alf-, Ans-, Arn-, Bald-, Bern-, Brand-,
  Brun-, Burg-, Diet-, Eber-, Eck-, Engel-, Erd-, Falk-, Folk-,
  Fried-, Ger-, Gisel-, Gott-, Gund-, Had-, Hart-, …) combined
  with second elements (-bert, -brecht, -brand, -burg, -diet,
  -fried, -ger, -hard, -hart, -helm, -her, -hold, -horst,
  -mar, -mund, -olf, -rad, -ram, -rand, -rat, -recht, -reich,
  -ried, -rud, -sieg, -wald, -ward, -wart, -wig, -win, -wolf,
  -wulf, -bald, -falk, -folk), including Latinised -us forms
  (Albertus, Hubertus style), short -o/-er/-ert/-i forms, and
  feminine second elements (-gard, -hild, -linde, -traud/-trud,
  -run, -wig, -burg, -friede) plus Latinate/diminutive
  -ina/-ine/-ette/-ia/-ika/-isa/-ana/-ena/-ela/-ella/-illa.
- **Surname base**: well-known common German surnames
  (Mueller, Schmidt, Schneider, Fischer, Weber, Meyer,
  Wagner, Becker, Hoffmann, Schulz, Koch, Bauer, Richter,
  Klein, Wolf, Schroeder, Neumann, Schwarz, Zimmermann,
  Krueger, Koenig, Weiss, Lang, Frank, Kaiser, Fuchs, Peters,
  Lehmann, Schmitt, Werner, …).
- **Compound surnames**: place/nature/quality stems (Ober-,
  Nieder-, Neu-, Alt-, Gross-, Klein-, Lang-, Kurz-, Weiss-,
  Schwarz-, Roth-, Gruen-, Schoen-, Hohen-, Linden-, Eichen-,
  Buchen-, Birken-, Tannen-, Rosen-, Sonnen-, Winter-,
  Sommer-, Herbst-, Acker-, Adler-, Ahorn-, Berg-, Stein-,
  Wald-, Feld-, Bach-, Brunnen-, Garten-, Hagen-, Hof-,
  Horst-, Insel-, Kamp-, Kapelle-, …) with -mann, -berg,
  -stein, -feld, -bach, -dorf, -hausen, -hof, -hofer, -meyer,
  -schmidt, -schneider, -mueller, -weber, -wagner, -fischer,
  -baecker, -koch, -richter, -klein, -bauer, -hoffmann,
  -schulz, -zimmermann, -krueger, -koenig, -kaiser, -graf,
  -herzog, -fuerst, and place suffixes -er, -ingen, -heim,
  -hausen, -dorf, -feld, -bach, -berg, -stein, -wald, -see,
  -tal, -grund, -hagen, -horst, -kamp, -rod, -scheid,
  -werth, -brunnen, -hof, -hofen, -stadt, -burg, -furt,
  -muende.
- **Patronymic/place surnames**: given name + -sen/-sohn/-s/
  -mann (Petersen, Paulsen style) and given name + place
  suffix (Karlberg, Friedrichshafen style: -berg, -stein,
  -feld, -bach, -dorf, -hausen, -hof, -heim, -burg, -stadt,
  -furt, -hafen, -haven, -muende, -see, -tal, -grund,
  -hagen, -horst, -kamp, -rod, -scheid, -werth, -brunnen,
  -wald).

### Transliteration

Pools are plain ASCII. German diacritics are transliterated
in the standard German ASCII spelling, **not** stripped:
ä → ae, ö → oe, ü → ue, ß → ss. Hence Mueller (Müller),
Schroeder (Schröder), Krueger (Krüger), Koenig (König),
Weiss (Weiß), Guenther (Günther), Juergen (Jürgen),
Baecker (Bäcker), Fuerst (Fürst), Hoehe (Höhe), Huegel
(Hügel), Gruen (Grün), Schoen (Schön), Gross (Groß).
Forms like "Muller" are deliberately not used.

### Pool split

First/middle: the most authentic base names sit in the first
pool; constructed candidates were deterministically shuffled
and dealt alternately between first and middle pools so both
pools mix compound, Germanic, and variant formations.
Surnames are gender-neutral in German; the male/female
surname split is arbitrary (alternating deal) purely to keep
all six pools disjoint, as in the other locales.

### Verification

Counts, case-insensitive uniqueness, disjointness across all
six pools, sortedness, and ASCII-alphabetic charset were
checked by script after generation: 6 × 3,000 = 18,000
entries, 18,000 unique, 0 overlaps.
