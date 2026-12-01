use freya::prelude::*;

use types::NoteContent;

#[component]
pub fn Line(note_content: NoteContent) -> Element {
    rsx! {
        rect {
            height: "{ note_content.height() }",

            paragraph {
                // TODO: text here...
            }
        }
    }
}

