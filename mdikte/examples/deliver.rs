//! Put a text into the window in front: `deliver auto|type|paste|copy TEXT`,
//! with `restore` after it to put the clipboard back.

use mdikte::config::Text;
use mdikte::deliver::{deliver, front};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [how, text, rest @ ..] = arguments.as_slice() else {
        return Err("usage: deliver auto|type|paste|copy TEXT [restore]".into());
    };
    let settings = Text {
        deliver: serde_json::from_value(how.as_str().into())?,
        restore_clipboard: !rest.is_empty(),
        ..Text::default()
    };
    eprintln!("{:?}", front().map(|front| front.program));
    let began = std::time::Instant::now();
    let done = deliver(text, &settings)?;
    eprintln!("{done:?} in {:.2} s", began.elapsed().as_secs_f64());
    Ok(())
}
