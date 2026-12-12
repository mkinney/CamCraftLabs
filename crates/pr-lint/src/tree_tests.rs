//! Tests of the checkout reader (CamCraftLabs#379): files of the checkout are
//! read, and no path of a patch reads a file outside it. Original design.

use std::fs;
use std::path::PathBuf;

use super::read;
use crate::diff;

/// A new folder with `checkout/` (a source file in it) beside `secret.rs`.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let dir = std::env::temp_dir().join(format!("pr-lint-tree-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("checkout/src")).unwrap();
        fs::write(dir.join("checkout/src/a.rs"), "inside\n").unwrap();
        fs::write(dir.join("secret.rs"), "outside\n").unwrap();
        Dir(dir)
    }

    fn root(&self) -> PathBuf {
        self.0.join("checkout")
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn files_of_the_checkout_are_read() {
    let dir = Dir::new("inside");
    let root = dir.root();
    for path in ["src/a.rs", "./src/a.rs"] {
        assert_eq!(read(&root, path), Ok(Some("inside\n".to_string())));
    }
    // Two dots inside a name are no parent component.
    fs::write(root.join("a..b.rs"), "dots\n").unwrap();
    assert_eq!(read(&root, "a..b.rs"), Ok(Some("dots\n".to_string())));
    // Not there, or not text: no content, and no error.
    fs::write(root.join("bin.rs"), [0u8, 1]).unwrap();
    for path in ["src/gone.rs", "bin.rs", "src"] {
        assert_eq!(read(&root, path), Ok(None), "{path}");
    }
}

#[test]
fn a_parent_component_is_refused() {
    let dir = Dir::new("parent");
    // The last one ends inside the checkout: `..` is refused wherever it leads.
    for path in ["../secret.rs", "src/../../secret.rs", "src/../src/a.rs"] {
        assert!(dir.root().join(path).exists(), "{path}");
        let e = read(&dir.root(), path).unwrap_err();
        assert!(e.contains(path) && e.contains("outside"), "{e}");
    }
}

#[test]
fn an_absolute_path_is_refused_as_the_patch_gives_it() {
    let dir = Dir::new("absolute");
    let secret = dir.0.join("secret.rs");
    // The `b/` that git prints is dropped, so `b//x` and a bare `/x` are both absolute.
    for prefix in ["", "b/"] {
        let patch = format!(
            "diff --git a/x b/x\n--- a/x\n+++ {prefix}{}\n@@ -1 +1 @@\n+x\n",
            secret.display()
        );
        let files = diff::parse(&patch);
        let path = files[0].new_path.as_deref().unwrap();
        assert_eq!(path, secret.to_str().unwrap());
        assert!(read(&dir.root(), path).unwrap_err().contains("outside"));
    }
}

#[cfg(unix)]
#[test]
fn a_link_is_read_only_when_it_stays_in_the_checkout() {
    use std::os::unix::fs::symlink;
    let dir = Dir::new("link");
    let root = dir.root();
    symlink(dir.0.join("secret.rs"), root.join("out.rs")).unwrap();
    symlink(&dir.0, root.join("up")).unwrap();
    symlink("src/a.rs", root.join("in.rs")).unwrap();
    for path in ["out.rs", "up/secret.rs"] {
        assert!(read(&root, path).unwrap_err().contains("outside"), "{path}");
    }
    assert_eq!(read(&root, "in.rs"), Ok(Some("inside\n".to_string())));
    // A root that is itself a link is the checkout it points to.
    symlink(&root, dir.0.join("root-link")).unwrap();
    assert_eq!(
        read(&dir.0.join("root-link"), "src/a.rs"),
        Ok(Some("inside\n".to_string()))
    );
}
