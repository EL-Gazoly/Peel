use peel_core::live::items::ItemBook;

fn book() -> ItemBook {
    ItemBook::parse(include_str!("fixtures/item.json")).unwrap()
}

#[test]
fn owned_components_come_off_the_price_once_each() {
    let book = book();
    assert_eq!(book.cost_left(3031, &[]), 3500);
    assert_eq!(book.cost_left(3031, &[1038, 1055]), 2200);
    // Two daggers in the recipe, one owned.
    assert_eq!(book.cost_left(6672, &[1042]), 2750);
    // A component of a component: Zeal's dagger inside Runaan's.
    assert_eq!(book.cost_left(3085, &[1042, 1042]), 2150);
    assert_eq!(book.cost_left(3085, &[3086]), 1450);
    assert_eq!(book.cost_left(3031, &[3031]), 0);
}

#[test]
fn second_boots_and_second_unique_items_conflict() {
    let book = book();
    assert!(book.conflicts(3047, &[3006]));
    assert!(book.conflicts(6673, &[3156]), "two Lifelines");
    assert!(book.conflicts(3156, &[6673]));
    assert!(
        book.conflicts(3033, &[3036]),
        "two armour penetration items"
    );
    assert!(
        !book.conflicts(3006, &[1001]),
        "a component is not a conflict"
    );
    assert!(!book.conflicts(3156, &[3155]), "nor is an upgrade");
    assert!(!book.conflicts(3033, &[3123]));
    assert!(!book.conflicts(3031, &[3006, 1038]));
}

#[test]
fn upgraded_forms_count_as_owned() {
    let book = book();
    assert!(book.owns(3006, &[3172]), "upgraded boots");
    assert!(book.owns(3004, &[3042]), "stacked into Muramana");
    assert!(!book.owns(3031, &[1038]));
    assert_eq!(book.cost_left(3006, &[3172]), 0);
}

#[test]
fn unknown_items_are_harmless() {
    let book = book();
    assert!(book.get(999_999).is_none());
    assert_eq!(book.cost_left(999_999, &[1038]), 0);
    assert!(!book.conflicts(999_999, &[1038]) && !book.owns(999_999, &[]));
    assert_eq!(book.value(&[999_999, 1038]), 1300);
}
