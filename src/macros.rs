/// From: rat-salsa (thanks thscharler)
/// This macro produces pattern matches for crossterm events.
///
/// Example:
/// ```rust ignore
/// match event {
///     ct_event!(keycode press Left) => self.move_to_prev(false),
///     ct_event!(keycode press Right) => self .move_to_next(false),
///     ct_event!(keycode press CONTROL-Left) => {
///         let pos = self.prev_word_boundary();
///         self.set_cursor(pos, false);
///     }
///     ct_event!(keycode press CONTROL_SHIFT-Left) => {
///         let pos = self.prev_word_boundary();
///         self.set_cursor(pos, true);
///     }
///     ct_event!(key press CONTROL-'a') => self.set_selection(0, self.len()),
///     ct_event!(key press c) | ct_event!(key press SHIFT-c) => self.insert_char( * c),
///
///     ct_event!(mouse down Left for column,row) => {
///         // ...
///     }
///     ct_event!(mouse drag Left for column, _row) => {
///         // ...
///     }
///     ct_event!(mouse moved) => {
///         // ...
///     }
/// }
/// ```
///
/// __Caveat__
/// press covers both KeyEventKind::Press and KeyEventKind::Repeat
/// which is probably what you expect. This macro doesn't cover
/// the case where those two need to be distinguished.
///
///
/// Syntax:
/// ```bnf
/// "key" ("press"|"release") (modifier "-")? "'" char "'"
/// "keycode" ("press"|"release") (modifier "-")? keycode
/// "mouse" ("down"|"up"|"drag") (modifier "-")? button "for" col_id "," row_id
/// "mouse" "any" (modifier)? ("for" mouseevt)?
/// "mouse" "moved" ("for" col_id "," row_id)?
/// "scroll" ("up"|"down") "for" col_id "," row_id
/// This macro produces pattern matches for crossterm events.
///
/// Example:
/// ```rust ignore
/// match event {
///     ct_event!(keycode press Left) => self.move_to_prev(false),
///     ct_event!(keycode press Right) => self .move_to_next(false),
///     ct_event!(keycode press CONTROL-Left) => {
///         let pos = self.prev_word_boundary();
///         self.set_cursor(pos, false);
///     }
///     ct_event!(keycode press CONTROL_SHIFT-Left) => {
///         let pos = self.prev_word_boundary();
///         self.set_cursor(pos, true);
///     }
///     ct_event!(key press CONTROL-'a') => self.set_selection(0, self.len()),
///     ct_event!(key press c) | ct_event!(key press SHIFT-c) => self.insert_char( * c),
///
///     ct_event!(mouse down Left for column,row) => {
///         // ...
///     }
///     ct_event!(mouse drag Left for column, _row) => {
///         // ...
///     }
///     ct_event!(mouse moved) => {
///         // ...
///     }
/// }
/// ```
///
/// __Caveat__
/// press covers both KeyEventKind::Press and KeyEventKind::Repeat
/// which is probably what you expect. This macro doesn't cover
/// the case where those two need to be distinguished.
///
///
/// Syntax:
/// ```bnf
/// "key" ("press"|"release") (modifier "-")? "'" char "'"
/// "keycode" ("press"|"release") (modifier "-")? keycode
/// "mouse" ("down"|"up"|"drag") (modifier "-")? button "for" col_id "," row_id
/// "mouse" "any" (modifier)? ("for" mouseevt)?
/// "mouse" "moved" ("for" col_id "," row_id)?
/// "scroll" ("up"|"down") "for" col_id "," row_id
/// "resized" "for" cols_id "," rows_id
/// "focus_gained"
/// "focus_lost"
/// "paste" identifier
/// ```
///
/// where
///
/// ```bnf
/// modifier := <<one of the KeyModifiers's>> | "CONTROL_SHIFT" | "ALT_SHIFT"
/// char := <<some character>>
/// keycode := <<one of the defined KeyCode's>>
/// button := <<one of the defined MouseButton's>>
/// ```
///
/// __Caveat__
/// `ct_event!(key press SHIFT-'f')` doesn't work. It must be
/// `ct_event!(key press SHIFT-'F')` with capital F. This holds for
/// any combination of SHIFT too.
///
#[macro_export]
macro_rules! ct_event {
    (key press $keychar:pat) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::Char($keychar),
            modifiers: $crate::macros::modifiers::NONE,
            kind: ratatui::crossterm::event::KeyEventKind::Press|ratatui::crossterm::event::KeyEventKind::Repeat,
            ..
        })
    };
    (key press ANY-$keychar:pat) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::Char($keychar),
            kind: ratatui::crossterm::event::KeyEventKind::Press|ratatui::crossterm::event::KeyEventKind::Repeat,
            ..
        })
    };
    (key press $mod:ident-$keychar:pat) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::Char($keychar),
            modifiers: $crate::macros::modifiers::$mod,
            kind: ratatui::crossterm::event::KeyEventKind::Press|ratatui::crossterm::event::KeyEventKind::Repeat,
            ..
        })
    };
    (key release $keychar:pat) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::Char($keychar),
            modifiers: $crate::macros::modifiers::NONE,
            kind: ratatui::crossterm::event::KeyEventKind::Release,
            ..
        })
    };
    (key release ANY-$keychar:pat) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::Char($keychar),
            kind: ratatui::crossterm::event::KeyEventKind::Release,
            ..
        })
    };
    (key release $mod:ident-$keychar:pat) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::Char($keychar),
            modifiers: $crate::macros::modifiers::$mod,
            kind: ratatui::crossterm::event::KeyEventKind::Release,
            ..
        })
    };

    (keycode press F($code:literal)) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::F($code),
            modifiers: $crate::macros::modifiers::NONE,
            kind: ratatui::crossterm::event::KeyEventKind::Press|ratatui::crossterm::event::KeyEventKind::Repeat,
            ..
        })
    };
    (keycode press $mod:ident-F($code:literal)) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::F($code),
            modifiers: $crate::macros::modifiers::$mod,
            kind: ratatui::crossterm::event::KeyEventKind::Press|ratatui::crossterm::event::KeyEventKind::Repeat,
            ..
        })
    };

    (keycode press Media($code:ident)) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::Media($code),
            modifiers: $crate::macros::modifiers::NONE,
            kind: ratatui::crossterm::event::KeyEventKind::Press|ratatui::crossterm::event::KeyEventKind::Repeat,
            ..
        })
    };
    (keycode press $mod:ident-Media($code:ident)) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::Media($code),
            modifiers: $crate::macros::modifiers::$mod,
            kind: ratatui::crossterm::event::KeyEventKind::Press|ratatui::crossterm::event::KeyEventKind::Repeat,
            ..
        })
    };

    (keycode press $code:ident) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::$code,
            modifiers: $crate::macros::modifiers::NONE,
            kind: ratatui::crossterm::event::KeyEventKind::Press|ratatui::crossterm::event::KeyEventKind::Repeat,
            ..
        })
    };
    (keycode press $mod:ident-$code:ident) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::$code,
            modifiers: $crate::macros::modifiers::$mod,
            kind: ratatui::crossterm::event::KeyEventKind::Press|ratatui::crossterm::event::KeyEventKind::Repeat,
            ..
        })
    };

    (keycode release F($code:literal)) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::F($code),
            modifiers: $crate::macros::modifiers::NONE,
            kind: ratatui::crossterm::event::KeyEventKind::Release,
            ..
        })
    };
    (keycode release $mod:ident-F($code:literal)) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::F($code),
            modifiers: $crate::macros::modifiers::$mod,
            kind: ratatui::crossterm::event::KeyEventKind::Release,
            ..
        })
    };
    (keycode release Media($code:ident)) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::Media($code),
            modifiers: $crate::macros::modifiers::NONE,
            kind: ratatui::crossterm::event::KeyEventKind::Release,
            ..
        })
    };
    (keycode release $mod:ident-Media($code:ident)) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::Media($code),
            modifiers: $crate::macros::modifiers::$mod,
            kind: ratatui::crossterm::event::KeyEventKind::Release,
            ..
        })
    };

    (keycode release $code:ident) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::$code,
            modifiers: $crate::macros::modifiers::NONE,
            kind: ratatui::crossterm::event::KeyEventKind::Release,
            ..
        })
    };
    (keycode release $mod:ident-$code:ident) => {
        ratatui::crossterm::event::Event::Key(ratatui::crossterm::event::KeyEvent {
            code: ratatui::crossterm::event::KeyCode::$code,
            modifiers: $crate::macros::modifiers::$mod,
            kind: ratatui::crossterm::event::KeyEventKind::Release,
            ..
        })
    };

    (mouse down $button:ident for $col:ident, $row:ident ) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::Down(ratatui::crossterm::event::MouseButton::$button),
            column: $col,
            row: $row,
            modifiers: $crate::macros::modifiers::NONE,
        })
    };
    (mouse down $mod:ident-$button:ident for $col:ident, $row:ident ) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::Down(ratatui::crossterm::event::MouseButton::$button),
            column: $col,
            row: $row,
            modifiers: $crate::macros::modifiers::$mod,
        })
    };
    (mouse up $button:ident for $col:ident, $row:ident ) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::Up(ratatui::crossterm::event::MouseButton::$button),
            column: $col,
            row: $row,
            modifiers: $crate::macros::modifiers::NONE,
        })
    };
    (mouse up $mod:ident-$button:ident for $col:ident, $row:ident ) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::Up(ratatui::crossterm::event::MouseButton::$button),
            column: $col,
            row: $row,
            modifiers: $crate::macros::modifiers::$mod,
        })
    };
    (mouse drag $button:ident for $col:ident, $row:ident ) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::Drag(ratatui::crossterm::event::MouseButton::$button),
            column: $col,
            row: $row,
            modifiers: $crate::macros::modifiers::NONE,
        })
    };
    (mouse drag $mod:ident-$button:ident for $col:ident, $row:ident ) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::Drag(ratatui::crossterm::event::MouseButton::$button),
            column: $col,
            row: $row,
            modifiers: $crate::macros::modifiers::$mod,
        })
    };


    (mouse any for $mouse:ident) => {
        ratatui::crossterm::event::Event::Mouse($mouse)
    };
    (mouse any $mod:ident for $mouse:ident ) => {
        ratatui::crossterm::event::Event::Mouse($mouse @ ratatui::crossterm::event::MouseEvent {
            modifiers: $crate::macros::modifiers::$mod,
            ..
        })
    };

    (mouse moved ) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::Moved,
            modifiers: $crate::macros::modifiers::NONE,
            ..
        })
    };
    (mouse moved for $col:ident, $row:ident) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::Moved,
            column: $col,
            row: $row,
            modifiers: $crate::macros::modifiers::NONE,
        })
    };

    (scroll $mod:ident down for $col:ident, $row:ident) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::ScrollDown,
            column: $col,
            row: $row,
            modifiers: $crate::macros::modifiers::$mod,
        })
    };
    (scroll down for $col:ident, $row:ident) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::ScrollDown,
            column: $col,
            row: $row,
            modifiers: $crate::macros::modifiers::NONE,
        })
    };
    (scroll down) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::ScrollDown,
            modifiers: $crate::macros::modifiers::NONE,
            ..
        })
    };
    (scroll $mod:ident up for $col:ident, $row:ident) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::ScrollUp,
            column: $col,
            row: $row,
            modifiers: $crate::macros::modifiers::$mod,
        })
    };
    (scroll up for $col:ident, $row:ident) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::ScrollUp,
            column: $col,
            row: $row,
            modifiers: $crate::macros::modifiers::NONE,
        })
    };
    (scroll up) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::ScrollUp,
            modifiers: $crate::macros::modifiers::NONE,
            ..
        })
    };

    //??
    (scroll left for $col:ident, $row:ident) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::ScrollLeft,
            column: $col,
            row: $row,
            modifiers: $crate::macros::modifiers::NONE,
        })
    };
    (scroll left) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::ScrollLeft,
            modifiers: $crate::macros::modifiers::NONE,
            ..
        })
    };
    //??
    (scroll right for $col:ident, $row:ident) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::ScrollRight,
            column: $col,
            row: $row,
            modifiers: $crate::macros::modifiers::NONE,
        })
    };
    (scroll right) => {
        ratatui::crossterm::event::Event::Mouse(ratatui::crossterm::event::MouseEvent {
            kind: ratatui::crossterm::event::MouseEventKind::ScrollRight,
            modifiers: $crate::macros::modifiers::NONE,
            ..
        })
    };

    (resized) => {
        ratatui::crossterm::event::Event::Resize(_, _)
    };
    (resized for $cols:ident, $rows:ident ) => {
        ratatui::crossterm::event::Event::Resize($cols, $rows)
    };
    (focus_gained) => {
        ratatui::crossterm::event::Event::FocusGained
    };
    (focus_lost) => {
        ratatui::crossterm::event::Event::FocusLost
    };
    (paste $value:ident) => {
        ratatui::crossterm::event::Event::Paste($value)
    };
}

pub mod modifiers {
    #![allow(unused)]
    use ratatui::crossterm::event::KeyModifiers;

    pub const NONE: KeyModifiers = KeyModifiers::NONE;
    pub const CONTROL: KeyModifiers = KeyModifiers::CONTROL;
    pub const SHIFT: KeyModifiers = KeyModifiers::SHIFT;
    pub const ALT: KeyModifiers = KeyModifiers::ALT;
    pub const META: KeyModifiers = KeyModifiers::META;
    pub const SUPER: KeyModifiers = KeyModifiers::SUPER;
    pub const HYPER: KeyModifiers = KeyModifiers::HYPER;
    pub const CONTROL_ALT: KeyModifiers = KeyModifiers::from_bits_truncate(0b0000_0110);
    pub const CONTROL_SHIFT: KeyModifiers = KeyModifiers::from_bits_truncate(0b0000_0011);
    pub const ALT_SHIFT: KeyModifiers = KeyModifiers::from_bits_truncate(0b0000_0101);
}
