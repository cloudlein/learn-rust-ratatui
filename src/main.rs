// Mengimpor enum dan struct untuk menangani input keyboard dari terminal
use crossterm::event::{KeyCode, KeyEventKind};

// Layout digunakan untuk membagi area terminal (horizontal / vertical)
use ratatui::layout::{Constraint, Layout, Rect};

// Trait dasar untuk widget dan styling teks
use ratatui::prelude::{Stylize, Widget};

// Digunakan untuk mengatur warna dan style
use ratatui::style::{Color, Style};

// Border dengan gaya tertentu (misalnya THICK)
use ratatui::symbols::border;

// Untuk menampilkan teks satu baris
use ratatui::text::Line;

// Widget UI yang kita pakai
use ratatui::widgets::{Block, Gauge};

// Terminal dan Frame utama dari ratatui
use ratatui::{DefaultTerminal, Frame};

// Untuk handling error IO
use std::io;

fn main() -> io::Result<()> {
    // Inisialisasi terminal (masuk ke mode raw terminal)
    let mut terminal = ratatui::init();

    // State aplikasi
    let mut app = App {
        exit: false,
        progress_bar_color: Color::Yellow,
    };

    // Jalankan aplikasi
    let app_result = app.run(&mut terminal);

    // Kembalikan terminal ke kondisi normal
    ratatui::restore();

    app_result
}

// Struct App = state utama aplikasi
pub struct App {
    // Menentukan apakah aplikasi harus keluar
    exit: bool,

    // Warna progress bar
    progress_bar_color: Color,
}

impl App {
    // Loop utama aplikasi
    fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            // Render UI setiap iterasi loop
            terminal.draw(|frame| self.draw(frame))?;

            // Membaca event (keyboard, mouse, dll)
            match crossterm::event::read()? {
                crossterm::event::Event::Key(key_event) => {
                    self.handle_key_event(key_event)?
                }
                _ => {}
            }
        }
        Ok(())
    }

    // Fungsi wrapper untuk menggambar UI
    fn draw(&self, frame: &mut Frame) {
        // App dirender sebagai widget
        frame.render_widget(self, frame.area());
    }

    // Menangani input keyboard
    fn handle_key_event(
        &mut self,
        key_event: crossterm::event::KeyEvent,
    ) -> io::Result<()> {
        // Hanya tangani event saat tombol benar-benar ditekan
        if key_event.kind == KeyEventKind::Press
            && key_event.code == KeyCode::Char('q')
        {
            // Tekan 'q' → keluar aplikasi
            self.exit = true;
        }

        Ok(())
    }
}

// Implementasi Widget untuk &App
// Artinya: App bisa dirender langsung oleh ratatui
impl Widget for &App {
    fn render(
        self,
        area: ratatui::prelude::Rect,
        buf: &mut ratatui::prelude::Buffer,
    ) {
        // Layout vertikal: 20% untuk title, 80% untuk konten
        let vertical_layout = Layout::vertical([
            Constraint::Percentage(20),
            Constraint::Percentage(80),
        ]);

        // Pecah area utama menjadi dua bagian
        let [title_area, gauge_area] = vertical_layout.areas(area);

        // Render judul di bagian atas
        Line::from("Process overview")
            .bold()
            .render(title_area, buf);

        // Teks instruksi (belum dirender, hanya contoh)
        let _instructions = Line::from(vec![
            " Change Color ".into(),
            "<C>".blue().bold(),
            " Quit ".into(),
            "<Q>".blue().bold(),
        ])
            .centered();

        // Block dengan border tebal dan title
        let block = Block::bordered()
            .title("Background Processes")
            .border_set(border::THICK);

        // Progress bar
        let progress_bar = Gauge::default()
            // Style gauge
            .gauge_style(Style::default())
            // Warna progress bar
            .fg(self.progress_bar_color)
            // Bungkus dengan block
            .block(block)
            // Label di dalam gauge
            .label("Process 1: 50%")
            // Nilai progress (0.0 - 1.0)
            .ratio(0.5);

        // Render progress bar secara manual
        progress_bar.render(
            Rect {
                x: gauge_area.left(),
                y: gauge_area.top(),
                width: gauge_area.width,
                height: 3, // tinggi gauge
            },
            buf,
        );
    }
}
