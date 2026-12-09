//! Tests of the unified diff reader: status marks, added-line numbering,
//! renames, binary payloads and the length lower bound.

use super::*;

#[test]
fn added_and_modified_files_with_numbering() {
    let patch = "\
diff --git a/src/new.rs b/src/new.rs
new file mode 100644
index 0000000..1111111
--- /dev/null
+++ b/src/new.rs
@@ -0,0 +1,3 @@
+line one
+line two
+line three
diff --git a/src/old.rs b/src/old.rs
index 2222222..3333333 100644
--- a/src/old.rs
+++ b/src/old.rs
@@ -10,2 +10,3 @@ fn main() {
 context
-removed
+added one
+added two
";
    let files = parse(patch);
    assert_eq!(files.len(), 2);
    assert_eq!(files[0].status(), Status::Added);
    assert_eq!(files[0].new_path.as_deref(), Some("src/new.rs"));
    assert_eq!(files[0].added.len(), 3);
    assert_eq!(
        files[0].added[0],
        AddedLine {
            line: 1,
            text: "line one".into()
        }
    );
    assert_eq!(files[0].max_new_line, 3);
    assert_eq!(files[1].status(), Status::Modified);
    assert_eq!(files[1].added.len(), 2);
    assert_eq!(files[1].added[0].line, 11);
    assert_eq!(files[1].added[1].line, 12);
    assert_eq!(files[1].max_new_line, 12);
}

#[test]
fn deleted_file_has_no_new_path() {
    let patch = "\
diff --git a/gone.rs b/gone.rs
deleted file mode 100644
index 4444444..0000000
--- a/gone.rs
+++ /dev/null
@@ -1,2 +0,0 @@
-line
-more
";
    let files = parse(patch);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].status(), Status::Deleted);
    assert_eq!(files[0].old_path.as_deref(), Some("gone.rs"));
    assert_eq!(files[0].new_path, None);
    assert!(files[0].added.is_empty());
}

#[test]
fn pure_rename_has_no_hunks() {
    let patch = "\
diff --git a/before/name.rs b/after/name.rs
similarity index 98%
rename from before/name.rs
rename to after/name.rs
";
    let files = parse(patch);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].status(), Status::Renamed);
    assert_eq!(files[0].old_path.as_deref(), Some("before/name.rs"));
    assert_eq!(files[0].new_path.as_deref(), Some("after/name.rs"));
    assert_eq!(files[0].max_new_line, 0);
}

#[test]
fn binary_files_are_marked_and_their_paths_read() {
    let patch = "\
diff --git a/a.bin b/a.bin
index 5555555..6666666 100644
Binary files a/a.bin and b/a.bin differ
diff --git a/b.rs b/b.rs
index 7777777..8888888 100644
--- a/b.rs
+++ b/b.rs
@@ -1 +1,2 @@
 old
+new
";
    let files = parse(patch);
    assert_eq!(files.len(), 2);
    assert!(files[0].binary);
    assert_eq!(files[0].new_path.as_deref(), Some("a.bin"));
    assert_eq!(files[1].added.len(), 1);
}

#[test]
fn git_binary_patch_payload_is_skipped() {
    let patch = "\
diff --git a/a.bin b/a.bin
index 5555555..6666666 100644
GIT binary patch
literal 12
dc8Z3!X
diff --git a/b.rs b/b.rs
index 7777777..8888888 100644
--- a/b.rs
+++ b/b.rs
@@ -1 +1,2 @@
 old
+new
";
    let files = parse(patch);
    // The binary file carries no path without a `Binary files` line, so it is
    // dropped; the payload must not leak into the next file.
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].new_path.as_deref(), Some("b.rs"));
    assert_eq!(files[0].added.len(), 1);
}

#[test]
fn no_newline_marker_does_not_move_the_counter() {
    let patch = "\
diff --git a/x.rs b/x.rs
--- a/x.rs
+++ b/x.rs
@@ -1,2 +1,3 @@
 a
+b
\\ No newline at end of file
+c
";
    let files = parse(patch);
    assert_eq!(files[0].added.len(), 2);
    assert_eq!(files[0].added[0].line, 2);
    assert_eq!(files[0].added[1].line, 3);
}

#[test]
fn empty_patch_has_no_files() {
    assert!(parse("").is_empty());
    assert!(parse("nothing here\n").is_empty());
}

#[test]
fn paths_with_spaces_survive() {
    let patch = "\
diff --git a/my dir/x.rs b/my dir/x.rs
--- a/my dir/x.rs
+++ b/my dir/x.rs
@@ -1 +1,2 @@
 a
+b
";
    let files = parse(patch);
    assert_eq!(files[0].new_path.as_deref(), Some("my dir/x.rs"));
    assert_eq!(files[0].added.len(), 1);
}
