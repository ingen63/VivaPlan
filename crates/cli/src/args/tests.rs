use super::*;

// #442/AK3: English ordinal numbers.
#[test]
fn issue_442_ak3_ordinal() {
    let cases = [
        (1u64, "1st"),
        (2, "2nd"),
        (3, "3rd"),
        (4, "4th"),
        (5, "5th"),
        (11, "11th"),
        (12, "12th"),
        (13, "13th"),
        (21, "21st"),
        (22, "22nd"),
        (23, "23rd"),
        (50, "50th"),
        (95, "95th"),
        (101, "101st"),
        (111, "111th"),
    ];
    for (n, want) in cases {
        assert_eq!(ordinal(n), want, "{n}");
    }
}

// #442/AK3: singular and plural.
#[test]
fn issue_442_ak3_count() {
    assert_eq!(count(0, "path", "paths"), "0 paths");
    assert_eq!(count(1u64, "path", "paths"), "1 path");
    assert_eq!(count(2, "path", "paths"), "2 paths");
    assert_eq!(count(1000, "path", "paths"), "1000 paths");
}
