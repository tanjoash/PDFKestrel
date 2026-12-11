use muda::accelerator::{Accelerator, Code, Modifiers};
use muda::{Menu, MenuItem, PredefinedMenuItem, Submenu};

pub fn create_menu() -> Result<Menu, muda::Error> {
    let menu = Menu::new();

    let pdf_kestrel_menu = Submenu::with_items(
        "PDFKestrel",
        true,
        &[&PredefinedMenuItem::quit(Some("Quit PDFKestrel"))],
    )?;

    let file_menu = Submenu::with_items(
        "File",
        true,
        &[&MenuItem::with_id(
            "open_pdf",
            "Open",
            true,
            Some(Accelerator::new(Modifiers::META, Code::KeyO)),
        )],
    )?;

    menu.append(&pdf_kestrel_menu)?;
    menu.append(&file_menu)?;

    Ok(menu)
}
