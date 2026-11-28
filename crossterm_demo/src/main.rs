use std::io::Write;

use crossterm::{
    ExecutableCommand, QueueableCommand, cursor,
    style::{self, Color, SetBackgroundColor, Stylize},
    terminal,
};

fn main() -> std::io::Result<()> {
    let mut stdout = std::io::stdout();
    stdout.execute(terminal::Clear(terminal::ClearType::All))?;

    for y in 0..20 {
        for x in 0..150 {
            if (y == 0 || y == 20 - 1) || (x == 0 || x == 150 - 1) {
                // in this loop we are more efficient by not flushing the buffer.
                stdout
                    .queue(cursor::MoveTo(x, y))?
                    // .queue(SetBackgroundColor(style::Color::Green))?
                    .queue(style::PrintStyledContent("█".magenta()))?
                    .queue(cursor::MoveTo(x, y))?;
                // .queue(style::PrintStyledContent("l".magenta()))?;
            }
        }
    }
    stdout.flush()?;
    // stdout.execute(cursor::MoveTo(5, 25));
    Ok(())
}
