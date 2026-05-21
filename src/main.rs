use eframe::egui;
mod firma;

fn main() -> Result<(), eframe::Error> {
    // 1. Cargamos los bytes del ícono compilados directamente en el binario
    let icono_bytes = include_bytes!("app_icon.png");

    // 2. Cargamos la imagen desde la memoria usando la biblioteca 'image'
    let icono_imagen = image::load_from_memory(icono_bytes)
        .expect("Error al cargar el ícono de la aplicación");
    let icono_rgba = icono_imagen.to_rgba8();
    let (ancho, alto) = icono_rgba.dimensions();

    // 3. Convertimos a IconData compatible con egui
    let icono_data = egui::IconData {
        rgba: icono_rgba.into_raw(),
        width: ancho,
        height: alto,
    };

    let opciones = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([540.0, 500.0]) // Aumentamos tamaño para evitar cualquier recorte vertical u horizontal
            .with_resizable(false)
            .with_icon(icono_data), // Asignamos el ícono a la ventana nativa
        ..Default::default()
    };

    eframe::run_native(
        "Digitalizador de Firmas",
        opciones,
        Box::new(|_cc| Ok(Box::new(AppFirma::default()))),
    )
}

struct AppFirma {
    ruta_entrada: String,
    ruta_salida: String,
    tolerancia: u8,
    intensidad: u8,
    suavizado: bool,
    mensaje_estado: String,
    es_exito: bool,
    
    // Elementos de progreso multihilo
    progreso: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    esta_procesando: std::sync::Arc<std::sync::atomic::AtomicBool>,
    resultado_canal: Option<std::sync::mpsc::Receiver<Result<(), String>>>,
}

impl Default for AppFirma {
    fn default() -> Self {
        Self {
            ruta_entrada: String::new(),
            ruta_salida: String::from("firma_limpia.png"),
            tolerancia: 140, // Tolerancia por defecto balanceada
            intensidad: 20,  // Oscurecimiento suave por defecto
            suavizado: true, // Anti-aliasing activado por defecto
            mensaje_estado: String::from("Selecciona una imagen para comenzar."),
            es_exito: true,
            progreso: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            esta_procesando: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            resultado_canal: None,
        }
    }
}

impl eframe::App for AppFirma {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let esta_procesando = self.esta_procesando.load(std::sync::atomic::Ordering::SeqCst);

        // Si estamos procesando en segundo plano, forzamos repintado continuo de la UI
        // para lograr una animación súper fluida en tiempo real de la barra de progreso.
        if esta_procesando {
            ui.ctx().request_repaint();
        }

        // Comprobamos de forma no bloqueante si el hilo de procesamiento ha terminado
        if let Some(ref rx) = self.resultado_canal {
            if let Ok(resultado) = rx.try_recv() {
                self.esta_procesando.store(false, std::sync::atomic::Ordering::SeqCst);
                self.resultado_canal = None;
                match resultado {
                    Ok(()) => {
                        self.mensaje_estado = String::from(
                            "[✓] ¡Firma digitalizada con éxito y guardada en destino!",
                        );
                        self.es_exito = true;
                    }
                    Err(error) => {
                        self.mensaje_estado = format!("[X] Error al procesar: {}", error);
                        self.es_exito = false;
                    }
                }
            }
        }

        // Habilitar la detección de archivos arrastrados (Drag & Drop) - Solo si no está procesando
        if !esta_procesando {
            ui.input(|i| {
                if let Some(archivo) = i.raw.dropped_files.first() {
                    if let Some(ref ruta) = archivo.path {
                        self.ruta_entrada = ruta.to_string_lossy().to_string();
                        if let Some(directorio) = ruta.parent() {
                            let ruta_final_salida = directorio.join("firma_limpia.png");
                            self.ruta_salida = ruta_final_salida.to_string_lossy().to_string();
                        }
                        self.mensaje_estado = String::from("[✓] Imagen cargada correctamente por Drag & Drop.");
                        self.es_exito = true;
                    }
                }
            });
        }

        ui.add_space(10.0);

        // Centrado de la interfaz en una columna simétrica de 480px de ancho
        ui.vertical_centered(|ui| {
            ui.set_max_width(480.0);

            // --- ENCABEZADO ---
            ui.vertical_centered(|ui| {
                ui.heading(egui::RichText::new("✒ DIGITALIZADOR DE FIRMAS").strong().size(22.0));
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new("Remueve el fondo blanco y optimiza tus firmas al instante")
                        .size(12.0)
                        .color(ui.visuals().weak_text_color()),
                );
            });

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            // Deshabilitamos los campos interactivos de las tarjetas mientras se procesa
            ui.add_enabled_ui(!esta_procesando, |ui| {
                // --- SECCIÓN DE ARCHIVOS (TARJETA) ---
                egui::Frame::group(ui.style())
                    .fill(ui.visuals().widgets.noninteractive.bg_fill)
                    .corner_radius(8)
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("Ubicación de Archivos").strong().size(13.0));
                            });
                            ui.add_space(6.0);

                            // Fila de archivo original
                            ui.horizontal(|ui| {
                                ui.label("Imagen Original:");
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    // Botón de buscar estilizado
                                    if ui.button("📁 Buscar").clicked() {
                                        let dialogo = rfd::FileDialog::new()
                                            .add_filter("Imágenes", &["jpg", "jpeg", "png", "bmp"])
                                            .pick_file();

                                        if let Some(ruta_pathbuf) = dialogo {
                                            self.ruta_entrada = ruta_pathbuf.to_string_lossy().to_string();

                                            if let Some(directorio) = ruta_pathbuf.parent() {
                                                let ruta_final_salida = directorio.join("firma_limpia.png");
                                                self.ruta_salida = ruta_final_salida.to_string_lossy().to_string();
                                            }
                                            self.mensaje_estado = String::from("Imagen seleccionada. Lista para procesar.");
                                            self.es_exito = true;
                                        }
                                    }
                                    let text_edit = egui::TextEdit::singleline(&mut self.ruta_entrada)
                                        .hint_text("Ruta del archivo original...");
                                    ui.add_sized([ui.available_width() - 8.0, 20.0], text_edit);
                                });
                            });

                            ui.add_space(8.0);

                            // Fila de archivo salida
                            ui.horizontal(|ui| {
                                ui.label("Ruta de Destino: ");
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let text_edit = egui::TextEdit::singleline(&mut self.ruta_salida);
                                    ui.add_sized([ui.available_width() - 8.0, 20.0], text_edit);
                                });
                            });
                        });
                    });

                ui.add_space(10.0);

                // --- SECCIÓN DE AJUSTES (TARJETA) ---
                egui::Frame::group(ui.style())
                    .fill(ui.visuals().widgets.noninteractive.bg_fill)
                    .corner_radius(8)
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("Ajustes de Procesamiento").strong().size(13.0));
                            });
                            ui.add_space(8.0);

                            // Slider de Tolerancia
                            ui.horizontal(|ui| {
                                ui.label("Tolerancia (Fondo):");
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.add_sized([ui.available_width() - 8.0, 20.0], egui::Slider::new(&mut self.tolerancia, 0..=255).show_value(true));
                                });
                            });
                            ui.add_space(6.0);

                            // Slider de Intensidad / Oscurecimiento
                            ui.horizontal(|ui| {
                                ui.label("Intensidad Tinta: ");
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.add_sized([ui.available_width() - 8.0, 20.0], egui::Slider::new(&mut self.intensidad, 0..=100).suffix("%"));
                                });
                            });
                            ui.add_space(8.0);

                            // Checkbox de Suavizado
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut self.suavizado, "Bordes Suaves (Anti-aliasing / Soft Alpha)");
                            });
                        });
                    });
            });

            ui.add_space(15.0);

            // --- BOTÓN PRINCIPAL Y BARRA DE PROGRESO ---
            ui.vertical_centered(|ui| {
                if esta_procesando {
                    // Mostramos la barra de progreso animada en lugar del botón
                    let valor_progreso = (self.progreso.load(std::sync::atomic::Ordering::SeqCst) as f32) / 100.0;
                    
                    ui.vertical(|ui| {
                        ui.add(
                            egui::ProgressBar::new(valor_progreso)
                                .text(format!("Procesando: {}%", (valor_progreso * 100.0) as u32))
                                .animate(true)
                        );
                    });
                } else {
                    let boton_activo = !self.ruta_entrada.is_empty();

                    ui.add_enabled_ui(boton_activo, |ui| {
                        let color_boton = if boton_activo {
                            egui::Color32::from_rgb(39, 174, 96) // Verde esmeralda si está activo
                        } else {
                            ui.visuals().widgets.inactive.bg_fill
                        };

                        let boton = egui::Button::new(
                            egui::RichText::new("✨ Quitar Fondo Blanco")
                                .color(egui::Color32::WHITE)
                                .strong()
                                .size(14.0),
                        )
                        .min_size(egui::vec2(220.0, 36.0))
                        .fill(color_boton);

                        if ui.add(boton).clicked() {
                            self.esta_procesando.store(true, std::sync::atomic::Ordering::SeqCst);
                            self.progreso.store(0, std::sync::atomic::Ordering::SeqCst);

                            let entrada = self.ruta_entrada.trim().to_string();
                            let salida = self.ruta_salida.trim().to_string();
                            let tolerancia = self.tolerancia;
                            let intensidad = self.intensidad;
                            let suavizado = self.suavizado;

                            let progreso_clone = self.progreso.clone();
                            let (tx, rx) = std::sync::mpsc::channel();
                            self.resultado_canal = Some(rx);

                            self.mensaje_estado = String::from("Iniciando procesamiento...");
                            self.es_exito = true;

                            // Lanzamos el procesamiento en un hilo en segundo plano (background thread)
                            // para no congelar la interfaz gráfica y poder mostrar el progreso en tiempo real.
                            std::thread::spawn(move || {
                                let res = firma::procesar_firma(&entrada, &salida, tolerancia, intensidad, suavizado, progreso_clone);
                                let _ = tx.send(res);
                            });
                        }
                    });
                }
            });

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(10.0);

            // Área de estado con estilo limpio
            let (color_fondo, color_texto) = if self.es_exito {
                (egui::Color32::from_rgba_unmultiplied(46, 204, 113, 20), egui::Color32::from_rgb(46, 204, 113))
            } else {
                (egui::Color32::from_rgba_unmultiplied(231, 76, 60, 20), egui::Color32::from_rgb(231, 76, 60))
            };

            egui::Frame::NONE
                .fill(color_fondo)
                .corner_radius(4)
                .inner_margin(egui::Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Estado:").strong().color(color_texto));
                        ui.label(egui::RichText::new(&self.mensaje_estado).color(color_texto));
                    });
                });
        });
    }
}
