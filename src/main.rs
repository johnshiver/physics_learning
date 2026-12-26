use spring_cart_lab::course::render_course_index;
use spring_cart_lab::model::{lab1_runs, SpringCartModel};
use spring_cart_lab::report::render_report;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let report_path = match std::env::args_os().nth(1) {
        Some(path) => PathBuf::from(path),
        None => default_report_path(),
    };
    let index_path = sibling_index_path(&report_path);

    let model = SpringCartModel::lab1();
    let runs = lab1_runs(&model);

    write_page(&report_path, &render_report(&model, &runs))?;
    write_page(&index_path, &render_course_index())?;

    println!("Lab 1 report written to {}", report_path.display());
    println!("Course contents written to {}", index_path.display());
    Ok(())
}

fn default_report_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("reports")
        .join("lab01_spring_cart.html")
}

fn sibling_index_path(report_path: &Path) -> PathBuf {
    match report_path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
    {
        Some(parent) => parent.join("index.html"),
        None => PathBuf::from("index.html"),
    }
}

fn write_page(path: &Path, contents: &str) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, contents)?;
    Ok(())
}
