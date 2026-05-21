# ✒️ Digitalizador de Firmas (DigitalizadorFirmas)

<p align="center">
  <img src="./src/app_icon.png" width="160" height="160" alt="Digitalizador de Firmas Logo">
</p>

<p align="center">
  <strong>Una herramienta de escritorio moderna, ultra-rápida y premium para remover el fondo blanco de firmas escaneadas y optimizarlas al instante para su uso digital.</strong>
</p>

---

## 🌟 Características Destacadas

*   **✨ Remoción de Fondo con Anti-aliasing (Bordes Suaves)**: Olvídate de los bordes pixelados o "dentados". El algoritmo implementa un filtrado de transparencia gradual (*Soft Alpha*) basado en la luminosidad de los píxeles para lograr un contorno perfectamente suave y natural.
*   **🎚️ Ajuste de Intensidad de Tinta**: ¿Tu firma fue escaneada con un bolígrafo muy claro o lápiz tenue? Regula la intensidad de tinta de **0% a 100%** para oscurecer los trazos, convirtiéndola en tinta digital sólida y legible.
*   **🧵 Procesamiento Multihilo Asíncrono**: La remoción de fondo se realiza en un hilo secundario independiente (`std::thread::spawn`), lo que mantiene la interfaz de usuario 100% responsiva y fluida, incluso al procesar imágenes de altísima resolución (DPI).
*   **📊 Barra de Progreso Animada e Interactiva**: Disfruta de una barra de progreso animada en tiempo real que te indica el avance exacto del procesamiento.
*   **📥 Arrastrar y Soltar (Drag & Drop)**: Carga tus imágenes de firma arrastrándolas directamente desde el explorador de archivos nativo de tu sistema operativo hacia la ventana de la aplicación.
*   **🎨 Interfaz Premium (Dark Mode)**: Diseñada con una estética oscura pulida, tarjetas agrupadas y botones estilizados con micro-interacciones.
*   **📦 Icono Compilado**: El hermoso ícono plateado y de neón está compilado estáticamente dentro del binario de Rust, haciéndolo portátil y autocontenido.

---

## 🛠️ Arquitectura Técnica

La aplicación está construida sobre el ecosistema nativo de Rust, lo que garantiza el máximo rendimiento y un consumo de recursos mínimo:

*   **GUI**: [egui](https://github.com/emilk/egui) / [eframe](https://github.com/emilk/egui/tree/master/crates/eframe) v0.34.2 (Framework gráfico de ejecución inmediata ultra-rápido).
*   **Procesamiento de Imagen**: [image](https://github.com/image-rs/image) v0.24. Procesamiento in-place en memoria RAM rápida utilizando mutación directa de buffers con `.pixels_mut()`, evitando copias redundantes y obteniendo velocidades instantáneas.
*   **Sincronización Multihilo**: Comunicación inter-hilos robusta mediante canales estándar `std::sync::mpsc` y sincronización del progreso de píxeles a través de contadores atómicos `Arc<AtomicUsize>`.
*   **Selector de Archivos**: [rfd](https://github.com/Polyfrost/rfd) (Rusty File Dialogs nativos del sistema operativo).

---

## 🚀 Instalación y Ejecución

### Prerrequisitos

Asegúrate de tener instalado el compilador de Rust y Cargo en tu sistema. Si no lo tienes, puedes instalarlo desde [rustup.rs](https://rustup.rs/).

En sistemas basados en Linux (como Debian/Ubuntu), instala los paquetes necesarios para compilar interfaces gráficas (GTK y X11):

```bash
sudo apt update
sudo apt install libx11-dev libxext-dev libxft-dev libxinerama-dev libxcursor-dev libxrandr-dev libxi-dev libdbus-1-dev libpango1.0-dev libglib2.0-dev
```

### Ejecutar la Aplicación

1. Clona este repositorio:
   ```bash
   git clone https://github.com/TU_USUARIO/DigitalizadorFirmas.git
   cd DigitalizadorFirmas
   ```
2. Compila y ejecuta la aplicación directamente en modo desarrollo:
   ```bash
   cargo run
   ```

### Construir para Producción (Release)

Si deseas empaquetar la aplicación con todas las optimizaciones del compilador para obtener la máxima velocidad y el menor tamaño de ejecutable:

```bash
cargo build --release
```
El ejecutable compilado estará disponible en la ruta:
`target/release/DigitalizadorFirmas`

---

## 📄 Licencia

Este proyecto está bajo la Licencia MIT. Consulta el archivo [LICENSE](./LICENSE) para obtener más detalles.
