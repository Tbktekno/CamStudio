fn main() {
    for lib in [
        "gtk-3.so.0",
        "gdk-3.so.0",
        "gobject-2.0.so.0",
        "glib-2.0.so.0",
        "X11.so.6",
    ] {
        println!("cargo:rustc-link-arg=-l:lib{lib}");
    }
}
