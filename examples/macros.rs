use short_id::id;
#[cfg(feature = "std")]
use short_id::ordered_id;

fn main() {
    // Use the convenient macro syntax
    let random = id!();
    println!("Random ID (macro):  {random}");
    assert_eq!(random.len(), 14);

    // Ordered IDs need the system clock, so they require the `std` feature
    #[cfg(feature = "std")]
    {
        let ordered = ordered_id!();
        println!("Ordered ID (macro): {ordered}");
        assert_eq!(ordered.len(), 14);
    }
}
