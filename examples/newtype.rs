use short_id::ShortId;

fn main() {
    // Create a random ID
    let id1 = ShortId::random();
    println!("Random ID: {}", id1);

    // Create a time-ordered ID (requires the `std` feature)
    #[cfg(feature = "std")]
    {
        let ordered = ShortId::ordered();
        println!("Ordered ID: {}", ordered);
        println!("Created at: {} us", ordered.timestamp_micros());
    }

    // Access as string slice
    let s: &str = id1.as_str();
    println!("As str: {}", s);

    // Use AsRef<str>
    print_id(&id1);

    // Convert to String via From<ShortId> for String
    let string: String = id1.clone().into();
    println!("Into String: {}", string);

    // Round-trip: convert back to ShortId via TryFrom<String>
    let id2 = ShortId::try_from(string).expect("valid short id string");
    println!("TryFrom String: {}", id2);

    // Compare IDs (PartialEq, Ord)
    // Note: ordering is meaningful only for IDs from ShortId::ordered()
    let id3 = ShortId::random();
    let id4 = ShortId::random();
    println!("\nIDs are equal: {}", id3 == id4);
    println!("ID3 < ID4: {}", id3 < id4);
}

fn print_id<T: AsRef<str>>(id: &T) {
    println!("Using AsRef: {}", id.as_ref());
}
