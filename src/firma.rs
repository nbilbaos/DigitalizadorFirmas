use image::Rgba;
use std::path::Path;

/// Toma una imagen de una firma sobre fondo blanco y la exporta con fondo transparente.
/// - `tolerancia`: Ajusta qué tan cercano al blanco debe ser un píxel para considerarse fondo (0-255).
/// - `intensidad`: Permite oscurecer/dar más contraste al trazo de la firma (0-100).
/// - `suavizado`: Si es true, aplica anti-aliasing y transparencia gradual. Si es false, es binario.
/// - `progreso`: Referencia atómica para reportar el avance en tiempo real al hilo de la UI.
pub fn procesar_firma(
    ruta_entrada: &str,
    ruta_salida: &str,
    tolerancia: u8,
    intensidad: u8,
    suavizado: bool,
    progreso: std::sync::Arc<std::sync::atomic::AtomicUsize>,
) -> Result<(), String> {
    // Inicializamos progreso en 0%
    progreso.store(0, std::sync::atomic::Ordering::SeqCst);

    // 1. Abrimos la imagen de entrada de forma segura
    let img = image::open(Path::new(ruta_entrada))
        .map_err(|e| format!("No se pudo abrir la imagen de entrada: {}", e))?;

    // 2. Convertimos la imagen a formato RGBA8 directamente para procesar en memoria rápida e in-place
    let mut img_rgba = img.into_rgba8();

    // 3. Calculamos límites para la lógica
    // Límite superior: Píxeles más claros que esto empiezan a ser transparentes
    let limite_blanco = 255.0 - (tolerancia as f32);
    
    // Rango de suavizado (por ejemplo, de 80 niveles de brillo)
    let rango_suave = 80.0;
    let limite_negro = (limite_blanco - rango_suave).max(0.0);

    // Factor de multiplicación de oscuridad (1.0 = original, 0.0 = negro absoluto en el extremo)
    let factor_oscuridad = 1.0 - (intensidad as f32 / 100.0).clamp(0.0, 1.0);

    let (ancho, alto) = img_rgba.dimensions();
    let total_pixels = ancho as u64 * alto as u64;
    let mut contador = 0u64;

    // 4. Procesamos cada píxel in-place de forma eficiente
    for pixel in img_rgba.pixels_mut() {
        let r = pixel[0];
        let g = pixel[1];
        let b = pixel[2];

        // Calculamos la luminosidad del píxel (Luma ITU-R BT.601)
        let luma = 0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32;

        if suavizado {
            // Lógica con suavizado (Anti-aliasing / Soft Alpha)
            let alpha = if luma >= limite_blanco {
                0
            } else if luma <= limite_negro {
                255
            } else {
                // Interpolación lineal del alfa en el rango suave
                let t = (limite_blanco - luma) / (limite_blanco - limite_negro);
                (t * 255.0).clamp(0.0, 255.0) as u8
            };

            // Aplicamos factor de oscuridad a los canales de color
            let r_nuevo = (r as f32 * factor_oscuridad).clamp(0.0, 255.0) as u8;
            let g_nuevo = (g as f32 * factor_oscuridad).clamp(0.0, 255.0) as u8;
            let b_nuevo = (b as f32 * factor_oscuridad).clamp(0.0, 255.0) as u8;

            *pixel = Rgba([r_nuevo, g_nuevo, b_nuevo, alpha]);
        } else {
            // Lógica binaria original (rápida pero con bordes dentados)
            let limite = 255 - tolerancia;
            if r >= limite && g >= limite && b >= limite {
                *pixel = Rgba([r, g, b, 0]);
            } else {
                let r_nuevo = (r as f32 * factor_oscuridad).clamp(0.0, 255.0) as u8;
                let g_nuevo = (g as f32 * factor_oscuridad).clamp(0.0, 255.0) as u8;
                let b_nuevo = (b as f32 * factor_oscuridad).clamp(0.0, 255.0) as u8;
                *pixel = Rgba([r_nuevo, g_nuevo, b_nuevo, 255]);
            }
        }

        // Reportamos progreso de manera fluida y dosificada (50 actualizaciones en total)
        contador += 1;
        if contador % (total_pixels / 50 + 1) == 0 {
            let proc = ((contador as f64 / total_pixels as f64) * 100.0) as usize;
            progreso.store(proc.min(99), std::sync::atomic::Ordering::SeqCst);
            // Pausa minúscula para suavizar la animación en la UI en hilos separados
            std::thread::sleep(std::time::Duration::from_millis(8));
        }
    }

    // 5. Guardamos la nueva imagen resultante en el disco duro
    img_rgba
        .save(Path::new(ruta_salida))
        .map_err(|e| format!("No se pudo guardar la imagen procesada: {}", e))?;

    // Completado al 100%
    progreso.store(100, std::sync::atomic::Ordering::SeqCst);
    Ok(())
}
