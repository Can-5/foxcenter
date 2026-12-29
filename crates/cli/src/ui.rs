use std::io::{BufRead, Write};

#[derive(Clone, Copy)]
pub enum Style {
    Bold,
    Dim,
    Fox,
    Good,
    Warn,
    Bad,
}

/// The terminal: what is written, what is asked, and whether it has colour.
pub struct Ui<'a> {
    pub input: &'a mut dyn BufRead,
    pub out: &'a mut dyn Write,
    pub err: &'a mut dyn Write,
    pub color: bool,
    /// Somebody can answer: both ends are a terminal.
    pub interactive: bool,
}

impl Ui<'_> {
    pub fn paint(&self, style: Style, text: &str) -> String {
        if !self.color {
            return text.into();
        }
        let code = match style {
            Style::Bold => "1",
            Style::Dim => "2",
            Style::Fox => "1;38;5;208",
            Style::Good => "32",
            Style::Warn => "33",
            Style::Bad => "1;31",
        };
        format!("\x1b[{code}m{text}\x1b[0m")
    }

    pub fn line(&mut self, text: &str) {
        if let Err(error) = writeln!(self.out, "{text}") {
            // A reader that left, as in `foxcenter mağaza | head`, is fine. A full disk is not.
            if error.kind() == std::io::ErrorKind::BrokenPipe {
                std::process::exit(0);
            }
            self.error(&format!("Çıktı yazılamadı: {error}"));
            std::process::exit(1);
        }
    }

    pub fn error(&mut self, text: &str) {
        let _ = self.out.flush();
        let label = self.paint(Style::Bad, "Hata:");
        let _ = writeln!(self.err, "{label} {text}");
    }

    /// One line from the user; `None` when there is nobody left to answer.
    pub fn ask(&mut self, question: &str) -> Option<String> {
        let _ = write!(self.out, "{question} ");
        let _ = self.out.flush();
        let mut answer = String::new();
        match self.input.read_line(&mut answer) {
            Ok(0) | Err(_) => {
                self.line("");
                None
            }
            Ok(_) => Some(answer.trim().to_owned()),
        }
    }

    /// Only a clear yes counts.
    pub fn confirm(&mut self, question: &str) -> bool {
        let answer = self
            .ask(&format!("{question} [e/H]"))
            .unwrap_or_default()
            .to_lowercase();
        matches!(answer.as_str(), "e" | "evet")
    }
}
