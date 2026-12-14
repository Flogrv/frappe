//! The recordings, compiled into the binary.

macro_rules! recordings {
    ($($id:literal $name:literal),+ $(,)?) => {
        /// id, display name, and its recordings in `Sound` order.
        pub static SWITCHES: &[(&str, &str, [&[u8]; 12])] = &[$((
            $id,
            $name,
            [
                include_bytes!(concat!("../../assets/switches/", $id, "/r0.wav")),
                include_bytes!(concat!("../../assets/switches/", $id, "/r1.wav")),
                include_bytes!(concat!("../../assets/switches/", $id, "/r2.wav")),
                include_bytes!(concat!("../../assets/switches/", $id, "/r3.wav")),
                include_bytes!(concat!("../../assets/switches/", $id, "/r4.wav")),
                include_bytes!(concat!("../../assets/switches/", $id, "/space.wav")),
                include_bytes!(concat!("../../assets/switches/", $id, "/back.wav")),
                include_bytes!(concat!("../../assets/switches/", $id, "/enter.wav")),
                include_bytes!(concat!("../../assets/switches/", $id, "/up.wav")),
                include_bytes!(concat!("../../assets/switches/", $id, "/up_space.wav")),
                include_bytes!(concat!("../../assets/switches/", $id, "/up_back.wav")),
                include_bytes!(concat!("../../assets/switches/", $id, "/up_enter.wav")),
            ],
        )),+];
    };
}

recordings! {
    "holypanda" "Holy Panda",
    "topre" "Topre",
    "cream" "NovelKeys Cream",
    "alpaca" "Alpaca",
    "turquoise" "Turquoise Tealios",
    "blackink" "Gateron Black Ink",
    "redink" "Gateron Red Ink",
    "mxblack" "Cherry MX Black",
    "mxbrown" "Cherry MX Brown",
    "mxblue" "Cherry MX Blue",
    "boxnavy" "Kailh Box Navy",
    "bluealps" "Alps SKCM Blue",
    "buckling" "Buckling Spring (Model M)",
}
