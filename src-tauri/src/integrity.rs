//! Permanent integrity checks for the registered catalogue assets (pack 0.6.0).
//!
//! Small and local on purpose: no image decoding and no extra dependencies. Every registered
//! `AssetDefinition` must exist on disk, its real file signature must agree with the declared
//! `media_type`, and the explicit Tauri resource list must contain exactly the registered assets
//! (no glob or directory entries). Registered bytes are pinned by SHA-256 so that a reviewed batch
//! cannot silently change and no unregistered legacy image can slip into the pack.
use application::desktop::reference_catalogue;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// SHA-256 of every registered asset file: the 3 Natsu assets, the 8 Senju images (same bytes as
/// before the extension/media type correction) and the 57 approved batch files.
const EXPECTED_SHA256: &[(&str, &str)] = &[
    (
        "asset:accessory:guren:amulet",
        "31a710881205cc818429795c2e53e6988eebc18fcdfae5dddac56608b9e64c9b",
    ),
    (
        "asset:accessory:guren:bangle",
        "5b677cde39272c626bd037e4f890033d97b8d13cfa5b50519c278dd43c257a3e",
    ),
    (
        "asset:accessory:guren:bracelet",
        "f1baca99f6e0bad250466ccd3b6091dbfe2f5764098c3a63afcc189626b1ef8a",
    ),
    (
        "asset:accessory:guren:gloves",
        "fbf031937a4ab1edc7ba4fa16705f75210a9a9c334d305bdec318f415501b11e",
    ),
    (
        "asset:accessory:guren:headband",
        "f804127ce9bed5e90c11056dbb5514a91cbda397ad7aa242e1b949e18b1135ca",
    ),
    (
        "asset:accessory:guren:necklace",
        "3645e41a61fc838cdd4bff7b730af723148864f6bc6920aeb3f407ffac7fa662",
    ),
    (
        "asset:accessory:guren:pendant",
        "996f249904b9868100efaff1b288277fb6592724e3af989043cc825638f03736",
    ),
    (
        "asset:accessory:guren:ring",
        "8aef37f01a9500742e189f456af7d82302e46399a64b78cb5d9646dbf4a0f1ab",
    ),
    (
        "asset:accessory:izanami:amulet",
        "7220c8d345aa876f0db495e674cf1f225a3b4c0ebd3af93be239cac8284e8b2c",
    ),
    (
        "asset:accessory:izanami:bangle",
        "9c09a98fc77e2cfbb74d7951660ba59b8a4fb8c49c8018e87b520e5e8ba114c1",
    ),
    (
        "asset:accessory:izanami:bracelet",
        "280df49c1f40697bbb11040036276a4422c1e16cb6660c3d3c378f1b40223652",
    ),
    (
        "asset:accessory:izanami:gloves",
        "c44f93525111c365037888454d97f0f6a846dd8931ac92ef2b15144c180443dc",
    ),
    (
        "asset:accessory:izanami:headband",
        "9864fa4c79ca17d2c52e2be8f9c2c2425d7d4683b94eaf00b6eea0b9b4cbd249",
    ),
    (
        "asset:accessory:izanami:necklace",
        "1e27d945abec160e6802993031faeea9ac44859dcc3a2c1c7663c3adfc0705e6",
    ),
    (
        "asset:accessory:izanami:pendant",
        "f3880ab278d7974acf83dac238f1a81f0c4ce4b9020766515f6d1f99f9afe38c",
    ),
    (
        "asset:accessory:izanami:ring",
        "5c77c2ee188e3031472237aac5ee0dd1eee5e85fb4376646bb071773d1c29e17",
    ),
    (
        "asset:accessory:radiance:amulet",
        "707300a74a0a5da63ce88bbe9a959785f15ef5ad26cc1ca562ab0ab3296e9462",
    ),
    (
        "asset:accessory:radiance:bangle",
        "a1a65a8d7910c064ad90f91c4466c165484e008a57e73c1c12396b73462531d6",
    ),
    (
        "asset:accessory:radiance:bracelet",
        "edc45db71bd004aca254c87047343964ad893342e7256626677c2f4d3bd038d7",
    ),
    (
        "asset:accessory:radiance:gloves",
        "83ed292e7ed6634df51adb962dc88c0b306fe60509abc00a4c695c490fb39d89",
    ),
    (
        "asset:accessory:radiance:headband",
        "25c4f17a99fe0b2846ac8d36bcf61d85a75d493e9fb16fae2d2db3853a3f0557",
    ),
    (
        "asset:accessory:radiance:necklace",
        "58c1ff536048b7bbca8a071370edac2620097920df77f588880a5513f06332b4",
    ),
    (
        "asset:accessory:radiance:pendant",
        "e3076d5225c2d0a27fcd3fa2f2f217356ee530b464cdc746c0f3fcc317403a12",
    ),
    (
        "asset:accessory:radiance:ring",
        "c3e116aa56a34d737960ccf6396f9b50d174d3042d70db37c1d16575f89e4d74",
    ),
    (
        "asset:equipment:iron_will:armor",
        "1b6a337761cb591035a896e32870a0f5e7de2a3b9b4547f526a5659e6b2f5385",
    ),
    (
        "asset:equipment:iron_will:belt",
        "708335d654eb9c97d4966025f9f6b908ef99d05f9b9a4f4382869c780cc0bd35",
    ),
    (
        "asset:equipment:iron_will:boots",
        "a8e296a48f17564d20a0373a3e4f323c199aba01f7d8c897da08461524ce3cb6",
    ),
    (
        "asset:equipment:iron_will:cloak",
        "a7900ff37785779171d42cf92ff89fbb70fb6b6630c12a77fdca369bdeb61c54",
    ),
    (
        "asset:equipment:iron_will:headband",
        "01d056231d9ca0d597796316844ec6c66461f9da6d52c71ccbe1b61bf778c8de",
    ),
    (
        "asset:equipment:iron_will:kunai",
        "23c298a7b427785be1a93df3542f6e62811a0734e66faa193a6dd5aae9b5593f",
    ),
    (
        "asset:equipment:iron_will:scroll",
        "2d4bb43047f42793c41ccfcee9d9960261c96245c1625c0c8b19b2bedb6ba61c",
    ),
    (
        "asset:equipment:iron_will:shuriken",
        "91c53b155cf8e10acc346ef03df97ab1c1c7a3970566f402d4688def04d8fa52",
    ),
    (
        "asset:equipment:izanami:armor",
        "63f0c86b570c1a3e9a06fe08aacafad06965d218b94482d460e8d9e774c410d2",
    ),
    (
        "asset:equipment:izanami:belt",
        "4ab86834d6d6dbc4428fe93127650ae9c5420f57b7bf5a5292cac0eddd6ae527",
    ),
    (
        "asset:equipment:izanami:boots",
        "bef5eff405ce0139f6c4e3f8cb7c719a5899d1f30113e1672368d2a1e7a74bb8",
    ),
    (
        "asset:equipment:izanami:cloak",
        "9eef270bfeee5cbfb2d301e468e69b81d26d516ea4a4fc31ea0452a9c87d1450",
    ),
    (
        "asset:equipment:izanami:headband",
        "6c8a2881fe5e582ab1995fc42622b1cb3b145929299c17028dde9a68c264582b",
    ),
    (
        "asset:equipment:izanami:kunai",
        "38f8091a73fd8d25760a29c00180ec3adf8168b768849ed347ba6af2f07eeffa",
    ),
    (
        "asset:equipment:izanami:scroll",
        "10b4bb64efb126246027d3aa641149748632e1350155af9278edf7866808b79f",
    ),
    (
        "asset:equipment:izanami:shuriken",
        "8f2be042e9fc943db17420c6b5112556e175f15ad8d83a8bdd8517874b691e7d",
    ),
    (
        "asset:equipment:yin_yang:armor",
        "b336f407eef2589836d8553d83fe3c534f9087e172462ea101c8e1de747e59b5",
    ),
    (
        "asset:equipment:yin_yang:belt",
        "dc5c9030e3103a944daedd2febb911fd89931ae17de0a3a2a429c8ca52bdab75",
    ),
    (
        "asset:equipment:yin_yang:boots",
        "39c204cb5133be43a2015ed4586cb2f0520cb4bf392df8383b87a123bf42e780",
    ),
    (
        "asset:equipment:yin_yang:cloak",
        "598e6e2812a104d8167e5de9d30d9134456e8bbea6b61f7c9ed465b77c6dd955",
    ),
    (
        "asset:equipment:yin_yang:headband",
        "a7634d6ea6468f038ff40696395b201eb83a83fd3c53e7ebd35bb583e715a866",
    ),
    (
        "asset:equipment:yin_yang:kunai",
        "90603f0857819c58a313e7749aa3e2f6fe35baf9730e553e7e24bf542e8f0ba7",
    ),
    (
        "asset:equipment:yin_yang:scroll",
        "7a17c28bd79279f73d1cf4408695989861a0a67c402d4fa0cd48d9bdadfd5471",
    ),
    (
        "asset:equipment:yin_yang:shuriken",
        "57e9c65632672bc57e8300bd8d1d9099f853dda13bfdbb45038ac2149eef41dd",
    ),
    (
        "asset:jigen:portrait",
        "0faeeaa381a3bfc15fb0f55404a493eb87d299c8495904aeefc625f4a952bf3b",
    ),
    (
        "asset:jigen:skill_preview",
        "a54f36f8640f05633fb382519c85d073588790b24e2858b366ca5332066c0d37",
    ),
    (
        "asset:jigen:stats_card",
        "9b52f56aeea733a4be73c053d1c570acff17871f0136faf05490aa3934084ce6",
    ),
    (
        "asset:natsu:portrait",
        "396c9d6c15c9faff2b830ccb36e910a08a069d95a17b7f373774b9b587f75da5",
    ),
    (
        "asset:natsu:skill_preview",
        "dc92edf7dd893b1eb752a82da80109d31fe0e1d2ba72e9f8a4e844dccdd9ca89",
    ),
    (
        "asset:natsu:stats_card",
        "917f6bada4f323f9cb188243d138a52edf0271b2cfba2d998dd45dda151185d2",
    ),
    (
        "asset:nezuko:portrait",
        "3784fa67f76f019c47f0d8b2e8ac0bcedaf6b7a9174874e6ef87424bda42714d",
    ),
    (
        "asset:nezuko:skill_preview",
        "1839cca947a711807315fd5c10325a9ac2e81bed5e81a442cff6a1647bc3267f",
    ),
    (
        "asset:nezuko:stats_card",
        "80123511d83ef8b93f1738851e6cad5577b592b3daca922a9d1ee81f3a00a4e0",
    ),
    (
        "asset:senju:amulet",
        "f8f18424e8d6d5a849e87460069f2fac2e9bb4286bc72006f2eee4a77d72ac65",
    ),
    (
        "asset:senju:bangle",
        "001ab19231b1069d09a1ab77292ceef6c6e7b1471b3c84efd57da2aa4efe5c18",
    ),
    (
        "asset:senju:bracelet",
        "610eee0928af3393ec87390778db9a03b7ade8cd2cba9fe700850e9e801cc8db",
    ),
    (
        "asset:senju:gloves",
        "7289aa7d1d0ec69e04187fbf0efbca3e1144e2cddbc9cfa94c4741116416cdc2",
    ),
    (
        "asset:senju:headband",
        "f05e6dcec8df66c6acc28f9a2bf21776745bda546368f111a9e592e15e555534",
    ),
    (
        "asset:senju:necklace",
        "e25dbdfa0e2c8178840fa6feeedf27602be3d31a4199127bebff6ab3b58b9e1d",
    ),
    (
        "asset:senju:pendant",
        "bf95943820ccae654547ae4744fdce192d59e3db546fd4a1f4ddbcdf1e7ccd4e",
    ),
    (
        "asset:senju:ring",
        "613afd52477383a8c56b62d0febe6a401ae9d010a05692c5242a10775d0fd7b5",
    ),
    (
        "asset:shodai:portrait",
        "96361dd01b7ba041023f720c1fe6caa59867e5e43378a33bdf819501234f6a9a",
    ),
    (
        "asset:shodai:skill_preview",
        "df2ea598302e9cb3354d12ff151682611f37ecdf06df3c43ea6e68618a4737e8",
    ),
    (
        "asset:shodai:stats_card",
        "5fb449f43ce98832d2508d279e37649cc4f383171ae7034f8cb4520fe93d43eb",
    ),
];

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Media type implied by the file signature, independent of extension and declaration.
fn sniff(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("image/gif")
    } else if bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}

fn sha256(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for block in message.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (state, value) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *state = state.wrapping_add(value);
        }
    }
    h.iter().map(|word| format!("{word:08x}")).collect()
}

struct Registered {
    id: String,
    relative_path: String,
    media_type: String,
}
fn registered() -> Vec<Registered> {
    reference_catalogue()
        .unwrap()
        .snapshot()
        .assets
        .assets
        .iter()
        .map(|a| Registered {
            id: a.id.as_str().to_owned(),
            relative_path: a.relative_path.as_str().to_owned(),
            media_type: a.media_type.clone(),
        })
        .collect()
}
fn asset_file(relative_path: &str) -> PathBuf {
    repository_root().join("assets").join(relative_path)
}
/// `bundle.resources` as (source, target); only the explicit object form is accepted.
fn tauri_resources() -> BTreeMap<String, String> {
    let config: Value = serde_json::from_str(
        &std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tauri.conf.json"))
            .unwrap(),
    )
    .unwrap();
    config["bundle"]["resources"]
        .as_object()
        .expect("bundle.resources must stay an explicit source -> target map")
        .iter()
        .map(|(source, target)| (source.clone(), target.as_str().unwrap().to_owned()))
        .collect()
}

#[test]
fn sha256_matches_the_published_test_vectors() {
    assert_eq!(
        sha256(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    // Two blocks after padding (56..63 bytes leave the length in a second block).
    assert_eq!(
        sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

#[test]
fn every_registered_asset_has_a_file_whose_signature_matches_its_media_type() {
    let assets = registered();
    assert_eq!(assets.len(), 68);
    for asset in &assets {
        let path = asset_file(&asset.relative_path);
        let bytes = std::fs::read(&path)
            .unwrap_or_else(|e| panic!("{} is registered but unreadable: {e}", asset.id));
        assert!(!bytes.is_empty(), "{}", asset.id);
        assert_eq!(
            sniff(&bytes),
            Some(asset.media_type.as_str()),
            "{}: declared {} but the file signature says otherwise ({})",
            asset.id,
            asset.media_type,
            asset.relative_path
        );
        let extension = asset.relative_path.rsplit('.').next().unwrap();
        let expected = match asset.media_type.as_str() {
            "image/jpeg" => "jpg",
            "image/png" => "png",
            "image/gif" => "gif",
            "image/webp" => "webp",
            other => panic!("unsupported media type {other}"),
        };
        assert_eq!(
            extension, expected,
            "{} has a misleading extension",
            asset.id
        );
    }
}

#[test]
fn tauri_resources_are_exactly_the_registered_assets() {
    let resources = tauri_resources();
    let mut expected = BTreeMap::new();
    for asset in registered() {
        expected.insert(
            format!("../assets/{}", asset.relative_path),
            format!("assets/{}", asset.relative_path),
        );
    }
    // Explicit list only: no glob, no directory, no legacy image.
    for (source, target) in &resources {
        assert!(!source.contains('*') && !source.ends_with('/'), "{source}");
        assert!(!target.contains('*') && !target.ends_with('/'), "{target}");
        assert!(
            Path::new(env!("CARGO_MANIFEST_DIR")).join(source).is_file(),
            "resource source missing: {source}"
        );
    }
    let missing: Vec<_> = expected
        .keys()
        .filter(|k| !resources.contains_key(*k))
        .collect();
    let extra: Vec<_> = resources
        .keys()
        .filter(|k| !expected.contains_key(*k))
        .collect();
    assert!(
        missing.is_empty(),
        "registered but not packaged: {missing:?}"
    );
    assert!(extra.is_empty(), "packaged but not registered: {extra:?}");
    assert_eq!(
        resources, expected,
        "resource targets must mirror the asset root layout"
    );
}

#[test]
fn entity_role_pairs_are_unique_and_reference_valid_entities() {
    let pack = reference_catalogue().unwrap();
    let snapshot = pack.snapshot();
    assert_eq!(snapshot.assets.entity_assets.len(), 68);
    let entities: BTreeMap<_, _> = pack
        .entities()
        .iter()
        .map(|e| (e.id.0.clone(), e.kind))
        .collect();
    let mut pairs = BTreeSet::new();
    let mut ids = BTreeSet::new();
    for reference in &snapshot.assets.entity_assets {
        let role = format!("{:?}", reference.role);
        // ADR-014 allows several assets per role in general; the shipped pack has exactly one.
        assert!(
            pairs.insert((reference.entity_id.0.clone(), role.clone())),
            "{} has two {role} assets in the shipped pack",
            reference.entity_id.0
        );
        assert!(
            ids.insert(reference.asset_id.as_str().to_owned()),
            "asset reused"
        );
        let kind = entities
            .get(&reference.entity_id.0)
            .unwrap_or_else(|| panic!("unknown entity {}", reference.entity_id.0));
        let ninja = matches!(kind, application::catalogue::EntityKind::Ninja);
        assert_eq!(
            ninja,
            role != "ItemImage",
            "{} / {role}",
            reference.entity_id.0
        );
    }
    // Every registered asset is referenced by exactly one entity.
    let registered: BTreeSet<_> = registered().into_iter().map(|a| a.id).collect();
    assert_eq!(registered, ids);
}

#[test]
fn registered_bytes_are_the_reviewed_batch_and_nothing_else() {
    let expected: BTreeMap<_, _> = EXPECTED_SHA256.iter().copied().collect();
    let assets = registered();
    assert_eq!(expected.len(), 68);
    assert_eq!(
        assets
            .iter()
            .map(|a| a.id.as_str())
            .collect::<BTreeSet<_>>(),
        expected.keys().copied().collect::<BTreeSet<_>>(),
        "the registered assets differ from the reviewed 0.6.0 set"
    );
    for asset in &assets {
        let bytes = std::fs::read(asset_file(&asset.relative_path)).unwrap();
        assert_eq!(sha256(&bytes), expected[asset.id.as_str()], "{}", asset.id);
    }
    let count = |prefix: &str| assets.iter().filter(|a| a.id.starts_with(prefix)).count();
    assert_eq!(count("asset:natsu:"), 3);
    assert_eq!(count("asset:senju:"), 8);
    assert_eq!(count("asset:equipment:"), 24);
    assert_eq!(count("asset:accessory:"), 24);
    for ninja in ["nezuko", "shodai", "jigen"] {
        assert_eq!(count(&format!("asset:{ninja}:")), 3, "{ninja}");
    }
}

#[test]
fn senju_assets_are_real_webp_with_their_original_ids_and_references() {
    let pack = reference_catalogue().unwrap();
    let snapshot = pack.snapshot();
    for slot in [
        "headband", "necklace", "pendant", "amulet", "bangle", "bracelet", "gloves", "ring",
    ] {
        let id = format!("asset:senju:{slot}");
        let asset = snapshot
            .assets
            .assets
            .iter()
            .find(|a| a.id.as_str() == id)
            .unwrap_or_else(|| panic!("{id}"));
        assert_eq!(
            asset.relative_path.as_str(),
            format!("images/accessories/senju-{slot}.webp")
        );
        assert_eq!(asset.media_type, "image/webp");
        assert!(snapshot.assets.entity_assets.iter().any(|r| {
            r.asset_id.as_str() == id && r.entity_id.0 == format!("accessory_piece:senju_{slot}")
        }));
        let bytes = std::fs::read(asset_file(asset.relative_path.as_str())).unwrap();
        assert_eq!(sniff(&bytes), Some("image/webp"));
        // The mislabelled originals are gone, not duplicated.
        assert!(!asset_file(&format!("images/accessories/senju-{slot}.jpg")).exists());
    }
}
