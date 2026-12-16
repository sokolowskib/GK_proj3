# Projekt 3 „Filtr barw”

Program przekształca kolory obrazu funkcją zadaną krzywą Béziera. Każda składowa R, G i B każdego piksela zamieniana jest na nową wartość odczytaną z krzywej. Przekształcenie można nałożyć na cały obraz albo malować nim pędzlem kołowym. Obok obrazu wyświetlane są histogramy trzech składowych, odświeżane po każdej zmianie.

Krzywą wybiera się z kilku gotowych filtrów albo rysuje samodzielnie w edytorze, przesuwając, dodając i usuwając punkty kontrolne.

Zamiast wczytywać obraz z pliku, można wygenerować obraz z przejściami kolorów interpolowanymi w czterech przestrzeniach barw: RGB, HSV, Lab i OkLab. Taki obraz edytuje się tak samo jak wczytany.

## Uruchomienie

Wymagany jest Rust w wersji obsługującej edycję 2024. Program kompilujemy i uruchamiamy poleceniem:

```
cargo run --release
```

Testy jednostkowe uruchamiamy poleceniem `cargo test`.

Obraz wczytuje się z menu File → Otwórz. Obsługiwane są pliki PNG, JPG i BMP. Jeśli pliku nie da się wczytać, błąd wypisywany jest na standardowe wyjście błędów, a program działa dalej z poprzednim obrazem.

File → Generuj obraz tworzy obraz z paskami interpolacji kolorów i ustawia go jako bieżący. Obraz ma 640 pikseli szerokości i składa się z trzech grup po cztery paski, oddzielonych czarnymi przerwami:

1. Grupa górna: od czerwonego (255, 0, 0) do białego.
2. Grupa środkowa: od zielonego (0, 255, 0) do białego.
3. Grupa dolna: od niebieskiego (0, 0, 255) do białego.

W każdej grupie paski idą od góry w kolejności RGB, HSV, Lab, OkLab. Każdy pasek składa się z 32 prostokątów o szerokości 20 pikseli, a pierwszy i ostatni mają dokładnie kolory końców.

Na początku każdego paska, 6 pikseli od lewej krawędzi i na środku jego wysokości, wpisana jest nazwa przestrzeni. Napis jest częścią obrazu, więc filtr i pędzel przekształcają go razem z paskiem, a histogram liczy jego piksele. Kolor napisu zależy od jasności koloru startowego paska, liczonej z wag Y = 0,2126 R + 0,7152 G + 0,0722 B. Przy jasności powyżej połowy napis jest czarny, inaczej biały, czyli biały na czerwonym i niebieskim, a czarny na zielonym.

Biblioteka `image` nie rysuje tekstu, dlatego napis rasteryzuje moduł `text` za pomocą biblioteki `ab_glyph`, czcionką Ubuntu Light w rozmiarze 18 pikseli. Czcionka pochodzi z `epaint_default_fonts`, czyli z zestawu czcionek wbudowanych w egui, więc nie ma osobnego pliku w repozytorium. Napis rysowany jest tak:

1. Litery układamy jedna za drugą: każda przesuwa pozycję kolejnej o swoją szerokość z czcionki.
2. Ze wszystkich liter wyznaczamy najwyższy i najniższy piksel napisu i przesuwamy napis w pionie tak, żeby środek między nimi wypadł na środku paska.
3. Dla każdego piksela litery biblioteka podaje, jaką jego część pokrywa kształt litery, od 0 do 1. Nowy kolor piksela to mieszanka koloru paska i koloru napisu w tej proporcji: kolor = pasek · (1 − pokrycie) + napis · pokrycie. Dzięki temu krawędzie liter są wygładzone.

## Obsługa

Okno składa się z czterech części: menu u góry, obrazu na środku, panelu ustawień i panelu histogramów po prawej.

Dokumentacja jest dostępna w programie pod klawiszem F1 albo przyciskiem „Pomoc (F1)” w menu. Ten sam klawisz zamyka okno pomocy.

### Panel ustawień

Tryb:

- Cały obraz – przekształcenie obejmuje cały obraz i nakłada się od razu po każdej zmianie krzywej.
- Pędzel – przekształcenie nakłada się tylko tam, gdzie malujemy. Kursor nad obrazem pokazuje biały okrąg pędzla.
- Promień – promień pędzla w pikselach obrazu, od 5 do 255.
- Przywróć oryginał – ustawia filtr „Brak filtra” i przywraca cały obraz do stanu z pliku.

Filtr:

- Brak filtra, Gamma, Jasność, Negacja, Zmiana kontrastu – gotowe krzywe. Wybranie filtra podmienia punkty kontrolne krzywej.
- Własna funkcja – zaznacza się sama po każdej ręcznej zmianie krzywej.

Pod listą filtrów znajduje się edytor krzywej o wymiarach 256 × 256. Oś pozioma to wartość składowej przed przekształceniem, oś pionowa to wartość po przekształceniu, obie od 0 do 255.

### Mysz

- LPM + przeciągnięcie na punkcie kontrolnym – przesunięcie punktu. Punkt chwytany jest, jeśli kursor jest od niego bliżej niż 14 pikseli.
- LPM w edytorze krzywej – dodanie punktu kontrolnego w miejscu kliknięcia.
- PPM na punkcie kontrolnym – usunięcie punktu. Pierwszego i ostatniego punktu nie da się usunąć.
- LPM na obrazie, kliknięcie lub przeciągnięcie – malowanie pędzlem w trybie „Pędzel”.

### Gotowe filtry

Punkty kontrolne gotowych filtrów:

```
Brak filtra       (0, 0), (255, 255)
Gamma             (0, 0), (40, 140), (255, 255)
Jasność           (0, 60), (195, 255), (255, 255)
Negacja           (0, 255), (255, 0)
Zmiana kontrastu  (0, 0), (100, 40), (155, 215), (255, 255)
```

„Brak filtra” i „Negacja” to proste, więc dają dokładnie funkcję tożsamościową i odwrócenie 255 − x. Pozostałe filtry przybliżają kształt danego przekształcenia jedną krzywą Béziera. „Gamma” nie jest więc dokładną funkcją potęgową, tylko wygiętą do góry krzywą o podobnym przebiegu, która rozjaśnia ciemne tony.

## Model danych

- **App** – stan aplikacji: tryb, wybrany filtr, promień pędzla, lista punktów kontrolnych krzywej, wczytany obraz, o ile jest, i indeks aktualnie przeciąganego punktu, o ile jakiś jest.
- **EditMode** – tryb: cały obraz albo pędzel.
- **FilterMode** – wybrany filtr. Metoda `control_points_from_filter` zwraca punkty kontrolne gotowego filtra, a dla własnej funkcji nic nie zwraca.
- **LoadedImage** – obraz oryginalny z pliku, obraz przekształcony, tekstura egui, z której rysowany jest obraz na ekranie, i histogram obrazu przekształconego. Obrazy przechowywane są jako `RgbaImage` z biblioteki `image`, czyli 4 bajty na piksel.
- **Histogram** – trzy tablice po 256 liczników, osobno dla R, G i B.

Oryginał nigdy się nie zmienia. Każde przekształcenie liczone jest od oryginału, a nie od poprzedniego wyniku, więc filtry się nie kumulują.

## Algorytmy

### Tablica przekształceń

Krzywa wyznacza funkcję z wartości 0–255 w wartości 0–255. Wejść jest tylko 256, więc zamiast liczyć krzywą dla każdego piksela, program raz wylicza tablicę przekształceń: element o indeksie x to nowa wartość dla starej wartości x. Przekształcenie piksela to wtedy trzy odczyty z tablicy:

```
R' = T[R],   G' = T[G],   B' = T[B]
```

Ta sama tablica działa na wszystkie trzy składowe. Składowa alfa nie jest zmieniana.

Tablica liczona jest od nowa przy każdym nałożeniu przekształcenia i przy każdym rysowaniu edytora krzywej.

### Krzywa Béziera

Wszystkie punkty kontrolne tworzą jedną krzywą Béziera stopnia o jeden mniejszego niż liczba punktów. Punkt krzywej dla parametru t z [0, 1] liczony jest algorytmem de Casteljau: w każdej rundzie zastępujemy każdą parę sąsiednich punktów punktem leżącym w ułamku t odcinka między nimi, aż zostanie jeden punkt.

Krzywa jest parametryczna, czyli t nie jest współrzędną x. Dlatego tablicę wypełniamy przez próbkowanie:

1. Tablicę inicjalizujemy funkcją tożsamościową, T[x] = x.
2. Dla t = 0, 1/2048, 2/2048, …, 1 liczymy punkt krzywej (x, y).
3. Zaokrąglamy x i y do liczb całkowitych i obcinamy do zakresu 0–255.
4. Zapisujemy T[x] = y.

2049 próbek wystarcza, żeby trafić w każdą kolumnę x, przez którą przechodzi krzywa. Edytor krzywej rysuje linię łamaną przez punkty (x, T[x]), więc pokazuje dokładnie tę funkcję, która trafia na obraz.

### Pędzel

Pozycja kursora przeliczana jest na piksel obrazu proporcjonalnie do położenia w wyświetlanym prostokącie, bo obraz może być na ekranie pomniejszony. Promień okręgu rysowanego pod kursorem skalowany jest tak samo, więc okrąg pokazuje faktyczny zasięg pędzla.

Przy każdym kliknięciu i w każdej klatce przeciągania:

1. Wyznaczamy kwadrat [x − r, x + r] × [y − r, y + r] obcięty do granic obrazu.
2. Dla każdego piksela kwadratu sprawdzamy, czy leży w kole: dx² + dy² ≤ r².
3. Piksele w kole dostają wartości z tablicy przekształceń zastosowanej do oryginału.

Ponieważ źródłem jest zawsze oryginał, wielokrotne malowanie w tym samym miejscu daje ten sam wynik co jednokrotne. Malowanie po zmianie krzywej nadpisuje wcześniejsze przekształcenie w tym miejscu.

### Histogram

Dla każdego piksela przekształconego obrazu zwiększamy licznik R[r], G[g] i B[b]. Histogram liczony jest od nowa po każdej zmianie obrazu i wyświetlany jako trzy wykresy słupkowe, po jednym słupku na każdą wartość 0–255.

### Interpolacja kolorów

Kolor k-tego z 32 prostokątów paska to kolor na drodze od A do B dla t = k/31. Kolory A i B podane są w RGB i wynik też musi być w RGB, bo tak wyświetla go ekran. Samą drogę liczymy jednak we współrzędnych wybranej przestrzeni:

1. Zamieniamy wartości A i B z 0–255 na 0–1.
2. Przeliczamy A i B na współrzędne przestrzeni.
3. Każdą z trzech współrzędnych interpolujemy osobno: c = a + t · (b − a).
4. Przeliczamy wynik z powrotem na RGB, mnożymy przez 255, zaokrąglamy i obcinamy do 0–255.

Krok 3 jest zawsze taki sam, ale prosta w różnych przestrzeniach daje na ekranie różne przejścia. Na przykład środek przejścia od niebieskiego do białego wychodzi w RGB jako (128, 128, 255), a w Lab jako (179, 139, 255), czyli fioletowawy.

Mnożenie macierzy 3 × 3 przez wektor to trzy iloczyny skalarne: każda współrzędna wyniku to iloczyn skalarny jednego wiersza macierzy z wektorem.

### Interpolacja w RGB

Interpolujemy wprost zapisane wartości R, G i B. Przeliczenie w krokach 2 i 4 jest tożsamością.

### Interpolacja w HSV

H to odcień, czyli kąt 0–360° na kole barw: 0° czerwony, 120° zielony, 240° niebieski. S to nasycenie od 0 dla szarości do 1 dla czystego koloru, a V to jasność. Przy max i min oznaczających największą i najmniejszą składową oraz d = max − min:

```
V = max
S = d / max            dla max > 0, inaczej 0
H = 60 · ((G − B) / d mod 6)   gdy max = R
H = 60 · ((B − R) / d + 2)     gdy max = G
H = 60 · ((R − G) / d + 4)     gdy max = B
```

Dla d = 0 kolor jest szary i odcień nie jest określony. Powrót do RGB dzieli koło na 6 sektorów po 60° i w każdym ustala, która składowa jest największa, środkowa i zerowa.

Biały ma S = 0, więc nie ma odcienia. Gdy jeden z końców ma S = 0, przyjmuje odcień drugiego końca. Inaczej przejście od niebieskiego, 240°, do białego szłoby po kole odcieni przez fiolet i róż do 0°. Odcień interpolowany jest wprost, bez szukania krótszej drogi po kole, co dla przejść do białego nie ma znaczenia.

### Kodowanie gamma

Wartości w sRGB nie są proporcjonalne do ilości światła. Oko lepiej rozróżnia ciemne tony, więc sRGB koduje ilość światła krzywą, która więcej wartości przeznacza na ciemne odcienie. Lab i OkLab opierają się na macierzach opisujących mieszanie światła, więc najpierw cofamy kodowanie, a na końcu nakładamy je z powrotem:

```
liniowa = c / 12,92                        dla c ≤ 0,04045
liniowa = ((c + 0,055) / 1,055)^2,4        w przeciwnym razie

c = 12,92 · liniowa                        dla liniowa ≤ 0,0031308
c = 1,055 · liniowa^(1/2,4) − 0,055        w przeciwnym razie
```

Na przykład wartość 128 odpowiada około 22% światła wartości 255.

### Interpolacja w Lab

1. Liniowe RGB przeliczamy na XYZ macierzą standardu sRGB.
2. Każdą składową XYZ dzielimy przez składową bieli D65: Xn = 0,95047, Yn = 1, Zn = 1,08883.
3. Na wynikach liczymy f(t) = t^(1/3) dla t > (6/29)³, a poniżej prostą t / (3 · (6/29)²) + 4/29, żeby uniknąć stromego pierwiastka przy zerze.
4. L = 116 · f(Y) − 16, a = 500 · (f(X) − f(Y)), b = 200 · (f(Y) − f(Z)).

L to jasność od 0 do 100, a to oś zielony–czerwony, b to oś niebieski–żółty. Powrót do RGB wykonuje te kroki w odwrotnej kolejności, z macierzą odwrotną.

### Interpolacja w OkLab

1. Liniowe RGB przeliczamy macierzą na LMS, czyli przybliżoną odpowiedź trzech rodzajów czopków w oku.
2. Z każdej składowej LMS liczymy pierwiastek trzeciego stopnia.
3. Drugą macierzą przeliczamy wynik na L, a i b.

Powrót: macierz odwrotna, podniesienie do sześcianu, macierz do liniowego RGB i nałożenie kodowania gamma. Macierze pochodzą z publikacji Björna Ottossona, autora OkLab. OkLab poprawia wadę Lab widoczną na obrazie: przejście od niebieskiego do białego nie skręca w fiolet.

## Założenia

- Przełączenie z trybu „Pędzel” na „Cały obraz” od razu nakłada bieżącą krzywą na cały obraz, więc ślady pędzla znikają.
- W trybie „Pędzel” zmiana filtra nie zmienia obrazu. Nowa krzywa działa dopiero przy kolejnym malowaniu.
- Nowy punkt kontrolny wstawiany jest na liście przed pierwszym punktem o większym x, żeby kolejność punktów odpowiadała kolejności na osi poziomej. Kliknięcie na prawo od ostatniego punktu nie dodaje punktu.
- Przeciąganego punktu nic nie ogranicza, więc krzywą można wygiąć tak, że nie będzie wykresem funkcji. Gdy krzywa kilka razy przechodzi przez tę samą kolumnę x, w tablicy zostaje wartość z największego t.
- Gdy krzywa nie pokrywa całego zakresu osi poziomej, na przykład po przesunięciu skrajnego punktu do środka, wartości poza nią nie są zmieniane.

## Środowisko

- Rust, edycja 2024
- eframe / egui 0.38 – okno, interfejs w trybie natychmiastowym, wyświetlanie obrazu jako tekstury i edytor krzywej rysowany przez `egui::Painter`
- egui_plot 0.39 – wykresy słupkowe histogramów
- image 0.25 – wczytywanie obrazów i przechowywanie pikseli
- rfd 0.18 – systemowe okno wyboru pliku
- ab_glyph 0.2 – rasteryzacja liter podpisów na wygenerowanym obrazie
- epaint_default_fonts 0.38 – czcionka podpisów, ta sama, której używa egui

Konwersje przestrzeni barw są napisane w programie, bez dodatkowych bibliotek, w module `color_spaces`. Testy sprawdzają, że dla każdej przestrzeni i każdej pary z kilku kolorów t = 0 i t = 1 dają dokładnie kolory końców, że biel ma w Lab i OkLab współrzędne odpowiednio (100, 0, 0) i (1, 0, 0), że wygenerowany obraz zaczyna się i kończy właściwymi kolorami oraz że podpis paska leży na środku jego wysokości i ma kolor zależny od koloru paska.
