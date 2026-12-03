//! Help overlay, opened from the shared Escape menu's Help entry.
use crate::app::App;
use crate::ui::*;
use macroquad::prelude::*;

const MENU_SHADE: Color = Color::new(0.020, 0.022, 0.024, 0.68);

impl App {
    pub(crate) fn draw_help_overlay(&mut self) {
        draw_rectangle(0.0, 0.0, ui_width(), ui_height(), MENU_SHADE);
        let panel = Rect::new(ui_width() * 0.5 - 290.0, 28.0, 580.0, 620.0);
        soft_panel(panel);
        label("Help", panel.x + 28.0, panel.y + 48.0, 30, TEXT_BRIGHT);
        self.draw_esc_help(panel);
    }

    fn draw_esc_help(&mut self, panel: Rect) {
        let copy = match self.screen {
            crate::screens::Screen::Auction => {
                "Auction: tap RAISE for one step, JUMP once for a double step, WAIT & READ ROOM for a rival tell, or WALK AWAY to protect the plan. Tap a rival for details."
            }
            crate::screens::Screen::PropertyDetail(_) => {
                "Research: buy a visible tier, choose a walk-away style, adjust the cap with -10k or +10k, then tap REGISTER TO BID. Tap READ REPORT for the complete findings."
            }
            crate::screens::Screen::Portfolio => {
                "Portfolio: select a holding. Resolve a due repair or rent review first; otherwise lease, improve, hold, or open Finance and Sale preparation."
            }
            _ => {
                "Scout: tap INSPECT to read a listing. Recover: use See Listings, address the selected holding, or Advance Week when no blocker remains."
            }
        };
        draw_wrapped_text(
            copy,
            panel.x + 30.0,
            panel.y + 104.0,
            panel.w - 60.0,
            18,
            TEXT,
        );
        label(
            "Help can be reopened from Menu (Esc) at any time.",
            panel.x + 30.0,
            panel.y + 300.0,
            16,
            TEXT_DIM,
        );
        if button(
            Rect::new(
                panel.x + 30.0,
                panel.y + panel.h - 68.0,
                panel.w - 60.0,
                48.0,
            ),
            "CLOSE",
            true,
            ButtonTone::Secondary,
        ) {
            self.esc_help_open = false;
        }
    }
}
