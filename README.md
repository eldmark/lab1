% Laboratorio 1: Relleno de polígonos

Marco Alejandro Díaz Castañeda — Carné 24229
Universidad del Valle de Guatemala — Gráficas por computadora

## Objetivo

Crear un algoritmo que pueda rellenar polígonos de más de 4 puntos.

## Estructura de branches

Cada polígono se dibuja en su propia branch. `main` sólo contiene commits de
merge de esas branches.

| Branch      | Dibuja                        | Relleno  | Orilla |
| ----------- | ----------------------------- | -------- | ------ |
| `Poligon-1` | Polígono 1                    | Amarillo | Blanca |
| `Poligon-2` | Polígono 2                    | Azul     | Blanca |
| `Poligon-3` | Polígono 3                    | Rojo     | Blanca |
| `Poligon-4` | Polígono 4 con 5 como agujero | Verde    | Blanca |

## Algoritmo

- `bresenham_line`: traza las orillas punto por punto.
- `build_edges`: arma la tabla de bordes de cada contorno (y superior, y
  inferior, x en el tope y pendiente inversa).
- `fill_row_range`: por cada fila calcula las intersecciones con los bordes
  activos, las ordena y pinta entre pares. La regla par-impar hace que un
  contorno interno quede como agujero sin pintar, que es como el polígono 5
  se recorta del polígono 4.
- El relleno se reparte entre hilos por rangos de filas; las orillas se
  dibujan encima al final.

El fondo es negro para que las orillas blancas sean visibles.

## Polígonos a dibujar

### Polígono 1

Puntos:

- (165, 380)
- (185, 360)
- (180, 330)
- (207, 345)
- (233, 330)
- (230, 360)
- (250, 380)
- (220, 385)
- (205, 410)
- (193, 383)

### Polígono 2

Puntos:

- (321, 335)
- (288, 286)
- (339, 251)
- (374, 302)

### Polígono 3

Puntos:

- (377, 249)
- (411, 197)
- (436, 249)

### Polígono 4

Puntos:

- (413, 177)
- (448, 159)
- (502, 88)
- (553, 53)
- (535, 36)
- (676, 37)
- (660, 52)
- (750, 145)
- (761, 179)
- (672, 192)
- (659, 214)
- (615, 214)
- (632, 230)
- (580, 230)
- (597, 215)
- (552, 214)
- (517, 144)
- (466, 180)

### Polígono 5

Puntos:

- (682, 175)
- (708, 120)
- (735, 148)
- (739, 170)

Este es un agujero dentro del polígono 4 y no debe ser pintado.

## Imagen final

En `main` se acumulan los cuatro merges, así que la imagen tiene todos los polígonos.

![Output final](output.png)
