# es_ES — provenance

## Person names

Pools: `person/{first,middle,last}_{male,female}.txt`,
3,000 names each, 18,000 total, all unique across pools
(case-insensitive), sorted, single-token ASCII alphabetic.
Unique capacity: **3,000 male / 3,000 female** people per
disjoint batch.

### Method — constructed, not attested

These pools are **constructed from authentic Spanish name
elements for faker use. They are not census data, not a
registry extract, and not an attested name dataset.** No
external dataset was copied; the starting point was
well-known Spanish names and naming patterns, expanded
combinatorially to reach 3,000 entries per pool while
keeping every entry plausible to a Spanish speaker. Many
entries are genuine common names; many others are novel
but regularly formed combinations that may be rare or
unattested as given names/surnames. Do not cite these
pools as evidence that a name is in use in Spain.

Element summary:

- **Given-name base**: well-known traditional/saint and
  modern names used in Spain (e.g. Jose, Antonio, Manuel,
  Francisco, Javier, David, Juan, Carlos, Jesus, Alejandro,
  Miguel, Angel, Rafael, Pedro, Pablo, Jorge, Sergio,
  Fernando, Luis, Alberto, Alvaro, Adrian, Ruben, Ivan,
  Oscar, Raul, Enrique, Ramon, Vicente, Ignacio, Joaquin,
  Salvador, Santiago, Andres, Eduardo, Roberto, Jaime,
  Mario, Victor, Emilio, Guillermo, Gabriel, Hugo, Marcos,
  Tomas; Maria, Carmen, Ana, Isabel, Dolores, Pilar, Lucia,
  Marta, Cristina, Laura, Elena, Rosa, Francisca, Antonia,
  Mercedes, Josefa, Teresa, Beatriz, Raquel, Sara, Patricia,
  Silvia, Nuria, Yolanda, Manuela, Concepcion, Rosario,
  Encarnacion, Amparo, Consuelo, Esperanza, Sofia, Martina,
  Valeria, Julia, Paula, Emma, Daniela, Carla, Alba).
- **Compound given names**: the Spanish double-name pattern
  written as one token with the second element's capital
  kept (JoseLuis, JuanCarlos, JoseAntonio, JoseMaria,
  JuanJose, JuanManuel, MariaCarmen, AnaMaria, MariaJose,
  MariaDolores, MariaPilar, MariaLuisa style). Multi-word
  names such as "Jose Luis" / "Maria Carmen" are adapted
  this way to keep pools single-token.
- **Latinate stem + suffix formation**: stems (Alejandr-,
  Albert-, Alfred-, Alvar-, Ambros-, Anton-, Armand-, Artur-,
  August-, Aureli-, Bartolom-, Basil-, Benit-, Bernard-,
  Bonifaci-, Calixt-, Camil-, Carl-, Casimir-, Cayetan-,
  Cecili-, Celestin-, Ciprian-, Claudi-, Clement-, Conrad-,
  Corneli-, Damian-, Daniel-, Dari-, Demetri-, Dieg-,
  Dionisi-, Doming-, Donat-, Eduard-, Eli-, Elise-, Emanuel-,
  Emili-, Enriqu-, Ernest-, Esteb-, Eugen-, Eusebi-, Fabian-,
  Facund-, Faust-, Federic-, Felician-, Felip-, Fermin-,
  Fernand-, Florentin-, Fortunat-, Francisc-, Gabriel-,
  Gaspar-, Gerard-, German-, Geronim-, Gervasi-, Gilbert-,
  Gonzal-, Gregori-, Guillerm-, Gustav-, Hector-, Hern-,
  Hilari-, Hipolit-, Horaci-, Hug-, Humbert-, Ignaci-,
  Ildefons-, Inocenci-, Isidor-, Jacint-, Jaim-, Jav-, Jes-,
  Joaquin-, Jorge-, Jose-, Juan-, Julian-, Just-, Leandr-,
  Leonard-, Leopold-, Lorenz-, Luc-, Marcelin-, Marcel-,
  Marcial-, Marc-, Marian-, Mari-, Martin-, Mate-, Matias-,
  Maurici-, Maxim-, Melchor-, Moises-, Narcis-, Nestor-,
  Nicol-, Norbert-, Octavi-, Olegari-, Oliveri-, Omar-,
  Orland-, Oscar-, Osvald-, Pascual-, Patrici-, Placido-,
  Rafael-, Ramir-, Ramon-, Raul-, Raymund-, Reinald-,
  Remigi-, Renan-, Rene-, Ricard-, Rigobert-, Robert-,
  Rodolf-, Rodrig-, Rogeli-, Roland-, Roman-, Roqu-,
  Rosend-, Rufin-, Salvador-, Samuel-, Santiag-, Santos-,
  Saturnin-, Sebastian-, Segund-, Serafin-, Severin-,
  Silvestr-, Simon-, Sixt-, Soter-, Tade-, Teodor-, Teofil-,
  Timote-, Toribi-, Ulises-, Urban-, Valentin-, Valerian-,
  Valeri-, Venanci-, Ventur-, Vicente-, Victor-, Vidal-,
  Virgili-, Wilfred-, Yag-, Zacarias-, Zenon-, Zoil-, …)
  with masculine -o/-io/-ino/-ano/-ico and, only on stems
  where they are authentic, -ardo (Bernardo, Ricardo,
  Eduardo), -erto (Alberto, Roberto, Humberto, Norberto,
  Rigoberto), -ando (Fernando, Armando, Rolando, Orlando,
  Hernando), -elo (Marcelo, Carmelo, Angelo), -on (Ramon,
  Simon, Gaston, Leon, Sanson, Salomon, Aaron), -el/-iel
  (Angel, Rafael, Gabriel, Daniel, Manuel, Miguel, Ismael,
  Samuel, Ezequiel, Uriel, Ariel), -ias (Elias, Isaias,
  Jeremias, Matias, Tobias, Zacarias), -eo (Mateo, Tadeo,
  Amadeo, Eliseo, Doroteo, Timoteo), -an (Adrian, Julian,
  Damian, Fabian, Sebastian, Cristian, Esteban, Hernan,
  Ivan, Juan, Roman, German, Tristan, Florian, Lucian),
  -in (Joaquin, Valentin, Agustin, Martin, Benjamin,
  Serafin, Crispin, Fermin), and diminutive -ito/-illo
  (Juanito, Pedrito, Carlito, Manuelito, Miguelito style);
  feminine -a/-ia/-ina/-ela/-ana/-ena/-isa and, only on
  suitable stems, -ita (Rosita, Juanita, Lupita, Carlita,
  Martita), -icia (Patricia, Alicia, Leticia), -anza
  (Esperanza, Constanza), plus -bel/-luz/-mar/-sol compounds
  (Maribel, Claribel, Rosabel, Anabel, Mariluz, Luzmar,
  Rosamar, Marisol).
- **Surname base**: well-known common Spanish surnames
  (Garcia, Rodriguez, Gonzalez, Fernandez, Lopez, Martinez,
  Sanchez, Perez, Gomez, Martin, Jimenez, Ruiz, Hernandez,
  Diaz, Moreno, Munoz, Alvarez, Romero, Alonso, Gutierrez,
  Navarro, Torres, Dominguez, Vazquez, Ramos, Gil, Serrano,
  Blanco, Suarez, Molina, Morales, Ortega, Delgado, Castro,
  Ortiz, Rubio, Marin, Sanz, Iglesias, Medina, Garrido,
  Cortes, Castillo, Santos, Lozano, Guerrero, Cano, Prieto,
  Mendez, Cruz, Flores, …).
- **Patronymics**: given-name stem + -ez (Fernandez,
  Gonzalez, Rodriguez, Sanchez, Alvarez, Benitez, Dominguez,
  Enriquez, Estevez, Felipez, Gutierrez, Hernandez, Jimenez,
  Lopez, Martinez, Mendez, Munoz, Perez, Ramirez, Ruiz,
  Suarez, Vazquez, Velazquez style), with -az/-iz/-oz only on
  suitable stems (Diaz, Ruiz, Ortiz, Munoz style).
- **Toponymic compounds**: Dela-, Villa-, Monte-, Casa-,
  Torre-, Pena-, Rio-, Val-, Campo-, Fuente-, Puerto-,
  Sierra-, Valle-, Vega-, Huerta-, Playa-, Isla-, Castillo-,
  Palacio-, Iglesia-, Capilla-, Ermita-, Molino-, Pozo-,
  Cueva-, Mina-, Salina-, Salinas- (Delatorre, Delacruz,
  Delafuente, Delapena, Delarosa, Delavega, Villanueva,
  Villalobos, Villaverde, Montenegro, Monteagudo, Valverde,
  Valbuena style; "de la Torre" etc. adapted to one token)
  with adjective/nature second elements, San- + male saint
  name and Santa- + female saint name place surnames
  (Sanjose, Sanantonio, Sanfrancisco, Santamaria, Santaana,
  Santacruz style), and nature stems (Oliv-, Pin-, Robled-,
  Castan-, Encin-, Alcornoc-, Hay-, Fresn-, Olm-, Alam-,
  Chop-, Sauc-, Mimbr-, Junc-, Carriz-, Espart-, Retam-,
  Jar-, Brez-, Helech-, Toj-, Aliag-, Coscoj-, Lentisc-,
  Madron-, Mirt-, Laurel-, Cipres-, Cedr-, Abet-, Enebr-,
  Sabin-, Tej-, Aceb-, Boj-, Durill-, Espin-, Majuel-,
  Endrin-, Cerez-, Guind-, Ciruel-, Almendr-, Nog-,
  Avellan-) with -al/-ar/-eda/-era/-edo/-ero/-ano/-eno/-ino/
  -oso (Olivar, Pinar, Robledal, Castanar, Encinar,
  Alcornocal, Fresneda, Olmeda, Alameda, Chopera, Sauceda,
  Mimbrera, Junceda, Carrizal, Espartal, Retamar, Jaral,
  Brezal, Helechal, Tojal, Aliagar, Coscojar style).
- **Occupational and demonym surnames**: Herrero, Carpintero,
  Zapatero, Panadero, Carnicero, Pescadero, Frutero,
  Verdulero, Lechero, Quesero, Vinatero, Cervecero,
  Destilador, Molinero, Hornero, Abogado, Alcalde, Alguacil,
  Arriero, Barbero, Cabrero, Calero, Cantero, Carbonero,
  Carretero, Cazador, Cerrajero, Cochero, Cocinero,
  Comerciante, Conductor, Confitero, Correero, Cortador,
  Costurero, Criado, Curtidor, Despensero, Dibujante,
  Dorador, Ebanista, Editor, Enfermero, Escribano, Escultor,
  Espartero, Estanquero, Fabricante, Farmaceutico, Farolero,
  Florero, Fogonero, Forjador, Fundidor, Gaitero, Ganadero,
  Grabador, Granjero, Guantero, Guardia, …; and demonyms
  Madrileno, Barcelones, Valenciano, Sevillano, Granadino,
  Cordobes, Malagueno, Murciano, Alicantino, Gaditano,
  Onubense, Jiennense, Almeriense, Toledano, Conquense,
  Guadalajareno, Albaceteno, Pacense, Cacereno, Corunes,
  Lucense, Orensano, Pontevedres, Asturiano, Cantabro,
  Leones, Zamorano, Salmantino, Vallisoletano, Palentino,
  Burgales, Soriano, Segoviano, Abulense, Riojano, Navarro,
  Alaves, Guipuzcoano, Vizcaino, Oscense, Zaragozano,
  Turolense, Gerundense, Leridano, Tarraconense,
  Castellonense, Mallorquin, Menorquin, Ibicenco, Canario,
  Tinerfeno, Grancanario, Lanzaroteno, Majorero, Palmero,
  Gomero, Herreno, Ceuti, Melillense.
- **Double surnames**: the Spanish two-surname pattern
  written as one token with the second surname's capital
  kept (GarciaRodriguez, LopezMartinez, SanchezRamos
  style), adapted to keep pools single-token.

### Transliteration

Pools are plain ASCII. Spanish diacritics are stripped /
transliterated: á → a, é → e, í → i, ó → o, ú → u,
ü → u, and **ñ → n**. Hence Garcia (García), Rodriguez
(Rodríguez), Gonzalez (González), Fernandez (Fernández),
Lopez (López), Martinez (Martínez), Sanchez (Sánchez),
Perez (Pérez), Gomez (Gómez), Martin (Martín), Jimenez
(Jiménez), Hernandez (Hernández), Diaz (Díaz), Munoz
(Muñoz), Pena (Peña), Jose (José), Maria (María), Lucia
(Lucía), Sofia (Sofía), Joaquin (Joaquín), Ramon (Ramón),
Tomas (Tomás), Andres (Andrés), Jesus (Jesús), Angel
(Ángel), Alvaro (Álvaro), Adrian (Adrián), Ruben (Rubén),
Ivan (Iván), Oscar (Óscar), Raul (Raúl), Inigo-style ñ
names likewise become Inigo. No "ny" spelling is used.

### Pool split

First/middle: the most authentic base names sit in the first
pool; constructed candidates were deterministically shuffled
and dealt alternately between first and middle pools so both
pools mix compound, stem+suffix, and diminutive formations.
Surnames are gender-neutral in Spanish; the male/female
surname split is arbitrary (alternating deal) purely to keep
all six pools disjoint, as in the other locales.

### Verification

Counts, case-insensitive uniqueness, disjointness across all
six pools, sortedness, and ASCII-alphabetic charset were
checked by script after generation: 6 × 3,000 = 18,000
entries, 18,000 unique, 0 overlaps.
