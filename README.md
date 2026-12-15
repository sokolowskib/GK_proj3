# Projekt 3 „Filtr barw”

Program przekształca kolory obrazu funkcją zadaną krzywą Béziera. Każda składowa R, G i B każdego piksela zamieniana jest na nową wartość odczytaną z krzywej. Przekształcenie można nałożyć na cały obraz albo malować nim pędzlem kołowym. Obok obrazu wyświetlane są histogramy trzech składowych, odświeżane po każdej zmianie.

Krzywą wybiera się z kilku gotowych filtrów albo rysuje samodzielnie w edytorze, przesuwając, dodając i usuwając punkty kontrolne.

## Uruchomienie

Wymagany jest Rust w wersji obsługującej edycję 2024. Program kompilujemy i uruchamiamy poleceniem:

```
cargo run --release
```

Obraz wczytuje się z menu File → Otwórz. Obsługiwane są pliki PNG, JPG i BMP. Jeśli pliku nie da się wczytać, błąd wypisywany jest na standardowe wyjście błędów, a program działa dalej z poprzednim obrazem.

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
