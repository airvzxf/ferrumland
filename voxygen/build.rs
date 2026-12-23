#[cfg(windows)]
fn main() {
    //Set executable logo with winres here:
    let mut res = winres::WindowsResource::new();
    res.set_icon("../assets/voxygen/logo.ico");
    // Without these, the properties of the .exe show the name of the crate.
    res.set("ProductName", "Ferrumland");
    res.set("FileDescription", "Ferrumland");
    res.compile().expect("failed to build executable logo.");
}

#[cfg(not(windows))]
fn main() {}
