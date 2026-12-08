use secp256k1::{schnorr, XOnlyPublicKey};
use std::str::FromStr;

pub struct Event {
    pub id: String, // NEAR:field-nothing-parses
    pub pubkey: String, // PLANT:field-parsed-key
    pub sig: String, // PLANT:field-parsed-sig
}

pub fn verify(event: &Event) -> Result<(), ()> {
    let sig = schnorr::Signature::from_str(&event.sig).map_err(|_| ())?; // PLANT:sig-parse
    if let Ok(key) = XOnlyPublicKey::from_str(&event.pubkey) { // PLANT:key-parse
        let _ = (sig, key);
    }
    Ok(())
}

pub fn verify_delegation(sigstr: &str) {
    let sig = schnorr::Signature::from_str(sigstr).unwrap(); // PLANT:sig-unwrap
    let _ = sig;
}

pub fn not_cryptography(text: &str) {
    let n = u64::from_str(text).unwrap(); // NEAR:other-from-str
    let m = local::Signature::from_str(text); // NEAR:local-type
    let shown = schnorr::Signature::from_str(text).map(|s| s.to_string()).ok().unwrap(); // PLANT:sig-parse-handled
    let _ = (n, m, shown);
}

mod local {
    pub struct Signature;
    impl Signature {
        pub fn from_str(_: &str) -> Self {
            Signature
        }
    }
}

pub fn filter_ids(candidates: &[String]) -> usize {
    candidates
        .iter()
        .filter(|x| x.len() == 64) // PLANT:len-64
        .filter(|x| x.len() > 3) // NEAR:len-3
        .count()
}

pub fn has_room(buffer: &[u8], other: &[u8]) -> bool {
    buffer.len() < other.len() // NEAR:len-no-number
}
