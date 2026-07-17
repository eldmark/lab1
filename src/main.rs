/// Marco Alejandro Díaz Castañeda
/// Carné 24229
/// Universidad del valle de Guatemala
/// Laboratorio 1 - Graficas por computadora
/// Objetivo: crear un algoritmo que pueda rellenar polígonos de más de 4 puntos.
///
use raylib::prelude::*;

// Declaro que es un punto y que es un color de 3 componentes (RGB) y hago una estructora para los bordes de los poligonos
// Esto va a facilitar el manejo de los bordes de los poligonos y su relleno
// Finalmente hago una estructura para los trabajos de relleno, que contiene los bordes y el color de relleno
struct Edge {
    y_top: i32,
    y_bot: i32,
    x_at_top: f64,
    inv_slope: f64,
}
struct FillJob {
    edges: Vec<Edge>,
    color: Color3,
}
type Point = (i32, i32);
type Color3 = [u8; 3];

const BACKGROUND: Color3 = [0, 0, 0];
const OUTLINE: Color3 = [255, 255, 255];

// algoritmo de bresenham para dibujar lineas entre dos puntos, devuelve un vector de puntos que forman la linea
pub fn bresenham_line(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<Point> {
    let mut points = Vec::new();

    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };

    let mut err = dx - dy;
    let mut x = x0;
    let mut y = y0;

    loop {
        points.push((x, y));

        if x == x1 && y == y1 {
            break;
        }

        let e2 = 2 * err;
        if e2 > -dy {
            err -= dy;
            x += sx;
        }
        if e2 < dx {
            err += dx;
            y += sy;
        }
    }

    points
}

/// Crea una tabla de bordes a partir de los contornos de un polígono.
/// Cada borde se representa como una estructura Edge que contiene la coordenada y superior e inferior,
/// la coordenada x en la parte superior y la pendiente inversa del borde.
///
fn build_edges(contours: &[Vec<Point>]) -> Vec<Edge> {
    let mut edges = Vec::new();
    for contour in contours {
        let n = contour.len();
        for i in 0..n {
            let (x0, y0) = contour[i];
            let (x1, y1) = contour[(i + 1) % n];
            if y0 == y1 {
                continue;
            }
            let (xa, ya, xb, yb) = if y0 < y1 {
                (x0, y0, x1, y1)
            } else {
                (x1, y1, x0, y0)
            };
            let inv_slope = (xb - xa) as f64 / (yb - ya) as f64;
            edges.push(Edge {
                y_top: ya,
                y_bot: yb,
                x_at_top: xa as f64,
                inv_slope,
            });
        }
    }
    edges
}

/// llena un rango de filas en la cuadrícula con los colores de relleno de los trabajos de relleno.
/// Recibe un slice mutable de filas, un desplazamiento y, una referencia a los trabajos de relleno y el ancho de la cuadrícula.
/// La regla par-impar hace que un contorno interno quede como agujero sin pintar.

fn fill_row_range(rows: &mut [Vec<Color3>], y_offset: i32, jobs: &[FillJob], width: i32) {
    for (i, row) in rows.iter_mut().enumerate() {
        let y = y_offset + i as i32;
        for job in jobs {
            let mut xs: Vec<f64> = job
                .edges
                .iter()
                .filter(|e| y >= e.y_top && y < e.y_bot)
                .map(|e| e.x_at_top + (y - e.y_top) as f64 * e.inv_slope)
                .collect();
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());

            for pair in xs.chunks(2) {
                if pair.len() < 2 {
                    continue;
                }
                let x_start = (pair[0].round() as i32).max(0);
                let x_end = (pair[1].round() as i32).min(width);
                for x in x_start..x_end {
                    row[x as usize] = job.color;
                }
            }
        }
    }
}

// Dibuja el contorno de un polígono en la cuadrícula utilizando el algoritmo de Bresenham.
fn draw_polygon_outline(
    grid: &mut [Vec<Color3>],
    width: i32,
    height: i32,
    contour: &[Point],
    color: Color3,
) {
    let n = contour.len();
    for i in 0..n {
        let (x0, y0) = contour[i];
        let (x1, y1) = contour[(i + 1) % n];
        for (x, y) in bresenham_line(x0, y0, x1, y1) {
            if x >= 0 && x < width && y >= 0 && y < height {
                grid[y as usize][x as usize] = color;
            }
        }
    }
}

struct Polygon {
    fill_contours: Vec<Vec<Point>>,
    outline_contours: Vec<Vec<Point>>,
    fill: Color3,
    line: Color3,
}

/// Rasteriza los polígonos: primero el relleno en paralelo por rangos de filas,
/// luego los contornos encima.
fn render(width: i32, height: i32, polygons: &[Polygon]) -> Vec<Vec<Color3>> {
    let jobs: Vec<FillJob> = polygons
        .iter()
        .map(|p| FillJob {
            edges: build_edges(&p.fill_contours),
            color: p.fill,
        })
        .collect();

    let mut grid = vec![vec![BACKGROUND; width as usize]; height as usize];

    let num_threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let rows_per_thread = (height as usize).div_ceil(num_threads).max(1);

    std::thread::scope(|scope| {
        let mut y_offset = 0i32;
        for chunk in grid.chunks_mut(rows_per_thread) {
            let jobs_ref = &jobs;
            let chunk_len = chunk.len() as i32;
            scope.spawn(move || {
                fill_row_range(chunk, y_offset, jobs_ref, width);
            });
            y_offset += chunk_len;
        }
    });

    for polygon in polygons {
        for contour in &polygon.outline_contours {
            draw_polygon_outline(&mut grid, width, height, contour, polygon.line);
        }
    }

    grid
}

/// Exporta la cuadrícula a PNG y BMP, y la muestra en una ventana.
fn show(width: i32, height: i32, grid: &[Vec<Color3>]) {
    let mut image = Image::gen_image_color(width, height, Color::BLACK);
    for y in 0..height {
        for x in 0..width {
            let [r, g, b] = grid[y as usize][x as usize];
            image.draw_pixel(x, y, Color::new(r, g, b, 255));
        }
    }
    image.export_image("output.png");
    image.export_image("output.bmp");
    println!("Guardado: output.png y output.bmp");

    let (mut rl, thread) = raylib::init()
        .size(width, height)
        .title("Lab1 - Relleno de poligonos")
        .build();
    rl.set_target_fps(60);

    let texture = rl
        .load_texture_from_image(&thread, &image)
        .expect("no se pudo cargar la textura");

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);
        d.draw_texture(&texture, 0, 0, Color::WHITE);
    }
}

fn main() {
    let width: i32 = 800;
    let height: i32 = 500;

    let poly1 = vec![
        (165, 380),
        (185, 360),
        (180, 330),
        (207, 345),
        (233, 330),
        (230, 360),
        (250, 380),
        (220, 385),
        (205, 410),
        (193, 383),
    ];
    let poly2 = vec![(321, 335), (288, 286), (339, 251), (374, 302)];
    let poly3 = vec![(377, 249), (411, 197), (436, 249)];
    let poly4 = vec![
        (413, 177),
        (448, 159),
        (502, 88),
        (553, 53),
        (535, 36),
        (676, 37),
        (660, 52),
        (750, 145),
        (761, 179),
        (672, 192),
        (659, 214),
        (615, 214),
        (632, 230),
        (580, 230),
        (597, 215),
        (552, 214),
        (517, 144),
        (466, 180),
    ];
    // El polígono 5 va en el mismo trabajo de relleno que el 4: al compartir la
    // tabla de bordes, la regla par-impar lo deja como agujero sin pintar.
    let poly5 = vec![(682, 175), (708, 120), (735, 148), (739, 170)];

    let polygons: Vec<Polygon> = vec![
        Polygon {
            fill_contours: vec![poly1.clone()],
            outline_contours: vec![poly1],
            fill: [255, 255, 0],
            line: OUTLINE,
        },
        Polygon {
            fill_contours: vec![poly2.clone()],
            outline_contours: vec![poly2],
            fill: [0, 0, 255],
            line: OUTLINE,
        },
        Polygon {
            fill_contours: vec![poly3.clone()],
            outline_contours: vec![poly3],
            fill: [255, 0, 0],
            line: OUTLINE,
        },
        Polygon {
            fill_contours: vec![poly4.clone(), poly5.clone()],
            outline_contours: vec![poly4, poly5],
            fill: [0, 255, 0],
            line: OUTLINE,
        },
    ];

    let grid = render(width, height, &polygons);
    show(width, height, &grid);
}
