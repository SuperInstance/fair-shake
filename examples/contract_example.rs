// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use fair_shake::{shake, Seed};
    let seed = Seed::from_phrase("the tide goes out at dusk");
    let commitment = seed.commit();
    let shaken = shake(&["north", "east", "south", "west"], &seed);
    assert!(commitment.verify(&seed) && shaken.verify(&seed));
    assert_eq!(shaken.order().len(), 4);
}
