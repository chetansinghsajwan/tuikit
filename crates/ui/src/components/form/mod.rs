//! `Form`: the popup with a few labelled one-line fields, for a question with more than one answer
//! (merge this branch into that one). Enter submits, Esc cancels. A field can offer suggestions:
//! Up and Down choose one, Tab fills it in and moves on. Tab and BackTab move between the fields.

use crate::Pane;
use crate::components::Context;
use crate::components::popup::Popup;
use crate::components::prompt::{self, Suggest};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{Event, KeyCode, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use tui_input::Input;
use unicode_width::UnicodeWidthStr;

/// The narrowest a form is drawn, so an empty field still leaves room to type.
const MIN_WIDTH: u16 = 44;

/// What a key press did to the form: left it open, submitted it or cancelled it.
#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    Open,
    Submit,
    Cancel,
}

/// One labelled field and the options it suggests, if it has any.
#[derive(Debug)]
struct Field {
    label: String,
    input: Input,
    suggest: Option<Suggest>,
}

/// The form: a title, the fields and the one being typed in.
#[derive(Debug)]
pub struct Form {
    title: String,
    fields: Vec<Field>,
    focus: usize,
}

impl Form {
    /// A form titled `title` with one field per `(label, start text)`. The first empty field has
    /// the focus, so a form with its answers filled in but one starts at the missing one.
    pub fn new(title: &str, fields: &[(&str, &str)]) -> Form {
        let fields: Vec<Field> = fields
            .iter()
            .map(|(label, text)| Field {
                label: (*label).to_string(),
                input: Input::new((*text).to_string()),
                suggest: None,
            })
            .collect();
        let focus = fields.iter().position(|f| f.input.value().is_empty()).unwrap_or(0);
        Form { title: title.to_string(), fields, focus }
    }

    /// Offer `items` as suggestions in the field at `index`.
    pub fn suggest(mut self, index: usize, items: Vec<String>) -> Form {
        if let Some(field) = self.fields.get_mut(index) {
            let mut suggest = Suggest::new(items);
            suggest.set_typed_text(field.input.value());
            field.suggest = Some(suggest);
        }
        self
    }

    /// What every field holds, in order.
    pub fn values(&self) -> Vec<&str> {
        self.fields.iter().map(|f| f.input.value()).collect()
    }

    /// Handles a key event and says whether the form stays open, was submitted or was cancelled.
    pub fn key(&mut self, ev: &Event) -> Answer {
        let Some(key) = keymap::pressed(ev) else { return Answer::Open };
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let last = self.fields.len().saturating_sub(1);

        // A field with suggestions uses Up and Down to choose; a plain one uses them to move.
        let has_suggest = self.fields[self.focus].suggest.is_some();
        let step: Option<isize> = match key.code {
            KeyCode::Down => Some(1),
            KeyCode::Up => Some(-1),
            KeyCode::Char('n') if ctrl => Some(1),
            KeyCode::Char('p') if ctrl => Some(-1),
            _ => None,
        };

        match key.code {
            KeyCode::Esc => return Answer::Cancel,
            KeyCode::Enter => return Answer::Submit,
            KeyCode::BackTab => self.focus = self.focus.saturating_sub(1),
            KeyCode::Tab => {
                let field = &mut self.fields[self.focus];
                if let Some(chosen) = field.suggest.as_ref().and_then(Suggest::selected) {
                    field.input = Input::new(chosen);
                }
                self.focus = (self.focus + 1).min(last);
            }
            _ => match step {
                Some(delta) if has_suggest => {
                    if let Some(suggest) = &mut self.fields[self.focus].suggest {
                        suggest.move_selection(delta);
                    }
                }
                Some(delta) => {
                    self.focus = self.focus.saturating_add_signed(delta).min(last);
                }
                None => {
                    let field = &mut self.fields[self.focus];
                    prompt::edit(&mut field.input, ev);
                    if let Some(suggest) = &mut field.suggest {
                        suggest.set_typed_text(field.input.value());
                    }
                }
            },
        }
        Answer::Open
    }

    /// Draws the form as a popup centred in `area`, one `label value` row per field, with the
    /// suggestions of the focused field above the popup.
    pub fn render(&self, area: Rect, buf: &mut Buffer, cx: &Context) {
        let theme = cx.theme;
        let c = &theme.colors;

        // The border and padding around the rows, measured on the pane instead of guessed.
        let probe = Rect::new(0, 0, 100, 100);
        let content = Pane::new().inner(cx, probe);
        let (chrome_width, chrome_height) =
            (probe.width - content.width, probe.height - content.height);

        let label_width = self.fields.iter().map(|f| f.label.width()).max().unwrap_or(0) + 2;
        let widest = self.fields.iter().map(|f| f.input.value().width() + 1).max().unwrap_or(0);
        let text_width = u16::try_from(label_width + widest).unwrap_or(u16::MAX);
        let width = text_width.saturating_add(chrome_width).max(MIN_WIDTH);
        let height =
            u16::try_from(self.fields.len()).unwrap_or(u16::MAX).saturating_add(chrome_height);

        let popup = Popup::new(&self.title).size(width, height);
        let outer = popup.rect(cx, area);
        let Some(inner) = popup.draw(cx, area, buf) else { return };

        let value_area_width = inner.width.saturating_sub(label_width as u16);
        for (i, field) in self.fields.iter().take(usize::from(inner.height)).enumerate() {
            let row = Rect { y: inner.y + i as u16, height: 1, ..inner };
            let focused = i == self.focus;

            let label_color = if focused { c.accent } else { c.muted };
            let label = format!("{:<width$}", field.label, width = label_width);
            Paragraph::new(Line::from(Span::styled(label, Style::new().fg(label_color.into()))))
                .render(row, buf);

            let value_row = Rect { x: row.x + label_width as u16, width: value_area_width, ..row };
            let scroll = field.input.visual_scroll(usize::from(value_row.width));
            Paragraph::new(prompt::line(cx, "", field.input.value()))
                .scroll((0, scroll as u16))
                .render(value_row, buf);
            if focused {
                prompt::cursor(
                    buf,
                    value_row,
                    "",
                    field.input.visual_cursor().saturating_sub(scroll),
                );
            }
        }

        // The options sit above the popup, in the column of the values.
        if let Some(suggest) = &self.fields[self.focus].suggest {
            let above = Rect {
                x: inner.x + label_width as u16,
                y: outer.y,
                width: value_area_width,
                height: 1,
            };
            suggest.render(cx, above, buf);
        }
    }
}

#[cfg(test)]
mod tests;
