/// Represents the different types of contents supported in a note.
#[derive(Clone, PartialEq)]
pub enum NoteContent {
    Heading1(String),
    Heading2(String),
    Heading3(String),
    Heading4(String),
    Heading5(String),
    Heading6(String),
    Paragraph(String),

    /// param: the language for highlighting.
    Code(String, String),

    /// Represents a single bullet point.
    /// param: the indentation level.
    Bullet(u8, String),

    /// Same as bullet but for numbering.
    Numbering(u8, String),

    /// Table.
    /// params: u8 - # of columns
    /// u32 - # of rows
    Table(TableContent),
}

#[derive(Clone, PartialEq)]
pub enum CellWidth {
    Fixed(u16),
    Percent(u8),
    Auto,
}

#[derive(Clone, PartialEq)]
pub enum CellFontWeight {
    Light,
    Regular,
    SemiBold,
    Bold,
}

#[derive(Clone, PartialEq)]
pub struct CellContent {
    pub text: String,
    pub witdh: CellWidth,
    pub font_weight: CellFontWeight,
    pub font_size: u16,
    pub font_color: [u8; 3],
}

#[derive(Clone, PartialEq)]
pub struct TableRow {
    pub cells: Vec<CellContent>,
}

#[derive(Clone, PartialEq)]
pub struct TableContent {
    pub rows: u16,
    pub columns: u8,
    pub heading_rows: TableRow,
    pub row_data: Vec<TableRow>,
}

impl NoteContent {
    pub fn height(&self) -> u16 {
        match self {
            NoteContent::Heading1(_) => 32,
            NoteContent::Heading2(_) => 28,
            NoteContent::Heading3(_) => 24,
            NoteContent::Heading4(_) => 20,
            NoteContent::Heading5(_) => 16,
            NoteContent::Heading6(_) => 12,
            _ => 16,
        }
    }
}

