// algorithm.rs
// Copyright 2026 Patrick Meade.
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published
// by the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

use serde::Serialize;

const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

#[allow(non_camel_case_types)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, clap::ValueEnum, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Algorithm {
    Adler32,
    AsconHash_256,
    BeltHash,
    Blake2b_512,
    Blake2s_256,
    Blake3,
    Crc32,
    Crc32c,
    Crc64Ecma,
    Fsb_160,
    Fsb_224,
    Fsb_256,
    Fsb_384,
    Fsb_512,
    Gost94CryptoPro,
    Gost94S2015,
    Gost94Test,
    Gost94UA,
    Groestl_224,
    Groestl_256,
    Groestl_384,
    Groestl_512,
    Jh_224,
    Jh_256,
    Jh_384,
    Jh_512,
    Keccak_224,
    Keccak_256,
    Keccak_384,
    Keccak_512,
    Kupyna_224,
    Kupyna_256,
    Kupyna_384,
    Kupyna_512,
    Md2,
    Md4,
    Md5,
    Ripemd_128,
    Ripemd_160,
    Ripemd_256,
    Ripemd_320,
    Sha1,
    Sha1Checked,
    Sha224,
    Sha256,
    Sha384,
    Sha512,
    Sha512_224,
    Sha512_256,
    Sha3_224,
    Sha3_256,
    Sha3_384,
    Sha3_512,
    Shabal_192,
    Shabal_224,
    Shabal_256,
    Shabal_384,
    Shabal_512,
    Sm3,
    Streebog_256,
    Streebog_512,
    Tiger,
    Tiger2,
    Whirlpool,
}

impl Algorithm {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Md2 => "md2",
            Self::Md4 => "md4",
            Self::Md5 => "md5",
            Self::Ripemd_128 => "ripemd-128",
            Self::Ripemd_160 => "ripemd-160",
            Self::Ripemd_256 => "ripemd-256",
            Self::Ripemd_320 => "ripemd-320",
            Self::Sha1 => "sha1",
            Self::Sha1Checked => "sha1-checked",
            Self::Sha224 => "sha224",
            Self::Sha256 => "sha256",
            Self::Sha384 => "sha384",
            Self::Sha512 => "sha512",
            Self::Sha512_224 => "sha512-224",
            Self::Sha512_256 => "sha512-256",
            Self::Sha3_224 => "sha3-224",
            Self::Sha3_256 => "sha3-256",
            Self::Sha3_384 => "sha3-384",
            Self::Sha3_512 => "sha3-512",
            Self::Keccak_224 => "keccak-224",
            Self::Keccak_256 => "keccak-256",
            Self::Keccak_384 => "keccak-384",
            Self::Keccak_512 => "keccak-512",
            Self::Blake2b_512 => "blake2b-512",
            Self::Blake2s_256 => "blake2s-256",
            Self::AsconHash_256 => "ascon-hash-256",
            Self::BeltHash => "belt-hash",
            Self::Fsb_160 => "fsb-160",
            Self::Fsb_224 => "fsb-224",
            Self::Fsb_256 => "fsb-256",
            Self::Fsb_384 => "fsb-384",
            Self::Fsb_512 => "fsb-512",
            Self::Gost94CryptoPro => "gost94-crypto-pro",
            Self::Gost94S2015 => "gost94-s2015",
            Self::Gost94Test => "gost94-test",
            Self::Gost94UA => "gost94-ua",
            Self::Groestl_224 => "groestl-224",
            Self::Groestl_256 => "groestl-256",
            Self::Groestl_384 => "groestl-384",
            Self::Groestl_512 => "groestl-512",
            Self::Jh_224 => "jh-224",
            Self::Jh_256 => "jh-256",
            Self::Jh_384 => "jh-384",
            Self::Jh_512 => "jh-512",
            Self::Kupyna_224 => "kupyna-224",
            Self::Kupyna_256 => "kupyna-256",
            Self::Kupyna_384 => "kupyna-384",
            Self::Kupyna_512 => "kupyna-512",
            Self::Shabal_192 => "shabal-192",
            Self::Shabal_224 => "shabal-224",
            Self::Shabal_256 => "shabal-256",
            Self::Shabal_384 => "shabal-384",
            Self::Shabal_512 => "shabal-512",
            Self::Sm3 => "sm3",
            Self::Streebog_256 => "streebog-256",
            Self::Streebog_512 => "streebog-512",
            Self::Tiger => "tiger",
            Self::Tiger2 => "tiger2",
            Self::Whirlpool => "whirlpool",
            Self::Blake3 => "blake3",
            Self::Crc32 => "crc32",
            Self::Crc32c => "crc32c",
            Self::Crc64Ecma => "crc64-ecma",
            Self::Adler32 => "adler32",
        }
    }
}

pub const ALL_ALGORITHMS: &[Algorithm] = &[
    Algorithm::Adler32,
    Algorithm::AsconHash_256,
    Algorithm::BeltHash,
    Algorithm::Blake2b_512,
    Algorithm::Blake2s_256,
    Algorithm::Blake3,
    Algorithm::Crc32,
    Algorithm::Crc32c,
    Algorithm::Crc64Ecma,
    Algorithm::Fsb_160,
    Algorithm::Fsb_224,
    Algorithm::Fsb_256,
    Algorithm::Fsb_384,
    Algorithm::Fsb_512,
    Algorithm::Gost94CryptoPro,
    Algorithm::Gost94S2015,
    Algorithm::Gost94Test,
    Algorithm::Gost94UA,
    Algorithm::Groestl_224,
    Algorithm::Groestl_256,
    Algorithm::Groestl_384,
    Algorithm::Groestl_512,
    Algorithm::Jh_224,
    Algorithm::Jh_256,
    Algorithm::Jh_384,
    Algorithm::Jh_512,
    Algorithm::Keccak_224,
    Algorithm::Keccak_256,
    Algorithm::Keccak_384,
    Algorithm::Keccak_512,
    Algorithm::Kupyna_224,
    Algorithm::Kupyna_256,
    Algorithm::Kupyna_384,
    Algorithm::Kupyna_512,
    Algorithm::Md2,
    Algorithm::Md4,
    Algorithm::Md5,
    Algorithm::Ripemd_128,
    Algorithm::Ripemd_160,
    Algorithm::Ripemd_256,
    Algorithm::Ripemd_320,
    Algorithm::Sha1,
    Algorithm::Sha1Checked,
    Algorithm::Sha224,
    Algorithm::Sha256,
    Algorithm::Sha384,
    Algorithm::Sha512,
    Algorithm::Sha512_224,
    Algorithm::Sha512_256,
    Algorithm::Sha3_224,
    Algorithm::Sha3_256,
    Algorithm::Sha3_384,
    Algorithm::Sha3_512,
    Algorithm::Shabal_192,
    Algorithm::Shabal_224,
    Algorithm::Shabal_256,
    Algorithm::Shabal_384,
    Algorithm::Shabal_512,
    Algorithm::Sm3,
    Algorithm::Streebog_256,
    Algorithm::Streebog_512,
    Algorithm::Tiger,
    Algorithm::Tiger2,
    Algorithm::Whirlpool,
];

pub(crate) trait StreamHasher: Send {
    fn update(&mut self, bytes: &[u8]);

    fn finalize_hex(self: Box<Self>) -> String;
}

macro_rules! define_digest_hasher {
    ($wrapper:ident, $make_fn:ident, $hasher:ty, $trait:path) => {
        #[allow(non_camel_case_types)]
        struct $wrapper($hasher);

        impl StreamHasher for $wrapper {
            fn update(&mut self, bytes: &[u8]) {
                <$hasher as $trait>::update(&mut self.0, bytes);
            }

            fn finalize_hex(self: Box<Self>) -> String {
                let digest = <$hasher as $trait>::finalize(self.0);
                hex_encode(digest.as_ref())
            }
        }

        fn $make_fn() -> Box<dyn StreamHasher> {
            Box::new($wrapper(<$hasher as $trait>::new()))
        }
    };
}

define_digest_hasher!(Md2Hasher, make_md2, md2::Md2, md2::Digest);
define_digest_hasher!(Md4Hasher, make_md4, md4::Md4, md4::Digest);
define_digest_hasher!(Md5Hasher, make_md5, md5::Md5, md5::Digest);
define_digest_hasher!(
    Ripemd128Hasher,
    make_ripemd_128,
    ripemd::Ripemd128,
    ripemd::Digest
);
define_digest_hasher!(
    Ripemd160Hasher,
    make_ripemd_160,
    ripemd::Ripemd160,
    ripemd::Digest
);
define_digest_hasher!(
    Ripemd256Hasher,
    make_ripemd_256,
    ripemd::Ripemd256,
    ripemd::Digest
);
define_digest_hasher!(
    Ripemd320Hasher,
    make_ripemd_320,
    ripemd::Ripemd320,
    ripemd::Digest
);
define_digest_hasher!(Sha1Hasher, make_sha1, sha1::Sha1, sha1::Digest);
define_digest_hasher!(
    Sha1CheckedHasher,
    make_sha1_checked,
    sha1_checked::Sha1,
    sha1_checked::Digest
);
define_digest_hasher!(Sha224Hasher, make_sha224, sha2::Sha224, sha2::Digest);
define_digest_hasher!(Sha256Hasher, make_sha256, sha2::Sha256, sha2::Digest);
define_digest_hasher!(Sha384Hasher, make_sha384, sha2::Sha384, sha2::Digest);
define_digest_hasher!(Sha512Hasher, make_sha512, sha2::Sha512, sha2::Digest);
define_digest_hasher!(
    Sha512_224Hasher,
    make_sha512_224,
    sha2::Sha512_224,
    sha2::Digest
);
define_digest_hasher!(
    Sha512_256Hasher,
    make_sha512_256,
    sha2::Sha512_256,
    sha2::Digest
);
define_digest_hasher!(Sha3_224Hasher, make_sha3_224, sha3::Sha3_224, sha3::Digest);
define_digest_hasher!(Sha3_256Hasher, make_sha3_256, sha3::Sha3_256, sha3::Digest);
define_digest_hasher!(Sha3_384Hasher, make_sha3_384, sha3::Sha3_384, sha3::Digest);
define_digest_hasher!(Sha3_512Hasher, make_sha3_512, sha3::Sha3_512, sha3::Digest);
define_digest_hasher!(
    Keccak_224Hasher,
    make_keccak_224,
    sha3::Keccak224,
    sha3::Digest
);
define_digest_hasher!(
    Keccak_256Hasher,
    make_keccak_256,
    sha3::Keccak256,
    sha3::Digest
);
define_digest_hasher!(
    Keccak_384Hasher,
    make_keccak_384,
    sha3::Keccak384,
    sha3::Digest
);
define_digest_hasher!(
    Keccak_512Hasher,
    make_keccak_512,
    sha3::Keccak512,
    sha3::Digest
);
define_digest_hasher!(
    Blake2b_512Hasher,
    make_blake2b_512,
    blake2::Blake2b512,
    blake2::Digest
);
define_digest_hasher!(
    Blake2s_256Hasher,
    make_blake2s_256,
    blake2::Blake2s256,
    blake2::Digest
);
define_digest_hasher!(
    AsconHash_256Hasher,
    make_ascon_hash_256,
    ascon_hash::AsconHash256,
    ascon_hash::Digest
);
define_digest_hasher!(
    BeltHashHasher,
    make_belt_hash,
    belt_hash::BeltHash,
    belt_hash::Digest
);
define_digest_hasher!(Fsb_160Hasher, make_fsb_160, fsb::Fsb160, fsb::Digest);
define_digest_hasher!(Fsb_224Hasher, make_fsb_224, fsb::Fsb224, fsb::Digest);
define_digest_hasher!(Fsb_256Hasher, make_fsb_256, fsb::Fsb256, fsb::Digest);
define_digest_hasher!(Fsb_384Hasher, make_fsb_384, fsb::Fsb384, fsb::Digest);
define_digest_hasher!(Fsb_512Hasher, make_fsb_512, fsb::Fsb512, fsb::Digest);
define_digest_hasher!(
    Gost94CryptoProHasher,
    make_gost94_crypto_pro,
    gost94::Gost94CryptoPro,
    gost94::Digest
);
define_digest_hasher!(
    Gost94S2015Hasher,
    make_gost94_s2015,
    gost94::Gost94s2015,
    gost94::Digest
);
define_digest_hasher!(
    Gost94TestHasher,
    make_gost94_test,
    gost94::Gost94Test,
    gost94::Digest
);
define_digest_hasher!(
    Gost94UAHasher,
    make_gost94_ua,
    gost94::Gost94UA,
    gost94::Digest
);
define_digest_hasher!(
    Groestl_224Hasher,
    make_groestl_224,
    groestl::Groestl224,
    groestl::Digest
);
define_digest_hasher!(
    Groestl_256Hasher,
    make_groestl_256,
    groestl::Groestl256,
    groestl::Digest
);
define_digest_hasher!(
    Groestl_384Hasher,
    make_groestl_384,
    groestl::Groestl384,
    groestl::Digest
);
define_digest_hasher!(
    Groestl_512Hasher,
    make_groestl_512,
    groestl::Groestl512,
    groestl::Digest
);
define_digest_hasher!(Jh_224Hasher, make_jh_224, jh::Jh224, jh::Digest);
define_digest_hasher!(Jh_256Hasher, make_jh_256, jh::Jh256, jh::Digest);
define_digest_hasher!(Jh_384Hasher, make_jh_384, jh::Jh384, jh::Digest);
define_digest_hasher!(Jh_512Hasher, make_jh_512, jh::Jh512, jh::Digest);
define_digest_hasher!(
    Kupyna_224Hasher,
    make_kupyna_224,
    kupyna::Kupyna224,
    kupyna::Digest
);
define_digest_hasher!(
    Kupyna_256Hasher,
    make_kupyna_256,
    kupyna::Kupyna256,
    kupyna::Digest
);
define_digest_hasher!(
    Kupyna_384Hasher,
    make_kupyna_384,
    kupyna::Kupyna384,
    kupyna::Digest
);
define_digest_hasher!(
    Kupyna_512Hasher,
    make_kupyna_512,
    kupyna::Kupyna512,
    kupyna::Digest
);
define_digest_hasher!(
    Shabal_192Hasher,
    make_shabal_192,
    shabal::Shabal192,
    shabal::Digest
);
define_digest_hasher!(
    Shabal_224Hasher,
    make_shabal_224,
    shabal::Shabal224,
    shabal::Digest
);
define_digest_hasher!(
    Shabal_256Hasher,
    make_shabal_256,
    shabal::Shabal256,
    shabal::Digest
);
define_digest_hasher!(
    Shabal_384Hasher,
    make_shabal_384,
    shabal::Shabal384,
    shabal::Digest
);
define_digest_hasher!(
    Shabal_512Hasher,
    make_shabal_512,
    shabal::Shabal512,
    shabal::Digest
);
define_digest_hasher!(Sm3Hasher, make_sm3, sm3::Sm3, sm3::Digest);
define_digest_hasher!(
    Streebog_256Hasher,
    make_streebog_256,
    streebog::Streebog256,
    streebog::Digest
);
define_digest_hasher!(
    Streebog_512Hasher,
    make_streebog_512,
    streebog::Streebog512,
    streebog::Digest
);
define_digest_hasher!(TigerHasher, make_tiger, tiger::Tiger, tiger::Digest);
define_digest_hasher!(Tiger2Hasher, make_tiger2, tiger::Tiger2, tiger::Digest);
define_digest_hasher!(
    WhirlpoolHasher,
    make_whirlpool,
    whirlpool::Whirlpool,
    whirlpool::Digest
);

static CRC_32: crc::Crc<u32> = crc::Crc::<u32>::new(&crc::CRC_32_ISO_HDLC);
static CRC_32C: crc::Crc<u32> = crc::Crc::<u32>::new(&crc::CRC_32_ISCSI);
static CRC_64_ECMA: crc::Crc<u64> = crc::Crc::<u64>::new(&crc::CRC_64_ECMA_182);

#[allow(non_camel_case_types)]
struct Crc32Hasher(crc::Digest<'static, u32>);

impl StreamHasher for Crc32Hasher {
    fn update(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    fn finalize_hex(self: Box<Self>) -> String {
        hex_encode(&self.0.finalize().to_be_bytes())
    }
}

fn make_crc32() -> Box<dyn StreamHasher> {
    Box::new(Crc32Hasher(CRC_32.digest()))
}

#[allow(non_camel_case_types)]
struct Crc32cHasher(crc::Digest<'static, u32>);

impl StreamHasher for Crc32cHasher {
    fn update(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    fn finalize_hex(self: Box<Self>) -> String {
        hex_encode(&self.0.finalize().to_be_bytes())
    }
}

fn make_crc32c() -> Box<dyn StreamHasher> {
    Box::new(Crc32cHasher(CRC_32C.digest()))
}

#[allow(non_camel_case_types)]
struct Crc64EcmaHasher(crc::Digest<'static, u64>);

impl StreamHasher for Crc64EcmaHasher {
    fn update(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    fn finalize_hex(self: Box<Self>) -> String {
        hex_encode(&self.0.finalize().to_be_bytes())
    }
}

fn make_crc64_ecma() -> Box<dyn StreamHasher> {
    Box::new(Crc64EcmaHasher(CRC_64_ECMA.digest()))
}

#[allow(non_camel_case_types)]
struct Adler32Hasher(adler2::Adler32);

impl StreamHasher for Adler32Hasher {
    fn update(&mut self, bytes: &[u8]) {
        self.0.write_slice(bytes);
    }

    fn finalize_hex(self: Box<Self>) -> String {
        hex_encode(&self.0.checksum().to_be_bytes())
    }
}

fn make_adler32() -> Box<dyn StreamHasher> {
    Box::new(Adler32Hasher(adler2::Adler32::new()))
}

struct Blake3Hasher(blake3::Hasher);

impl StreamHasher for Blake3Hasher {
    fn update(&mut self, bytes: &[u8]) {
        self.0.update(bytes);
    }

    fn finalize_hex(self: Box<Self>) -> String {
        hex_encode(self.0.finalize().as_bytes())
    }
}

fn make_blake3() -> Box<dyn StreamHasher> {
    Box::new(Blake3Hasher(blake3::Hasher::new()))
}

pub(crate) fn make_hasher(algo: Algorithm) -> Box<dyn StreamHasher> {
    match algo {
        Algorithm::Md2 => make_md2(),
        Algorithm::Md4 => make_md4(),
        Algorithm::Md5 => make_md5(),
        Algorithm::Ripemd_128 => make_ripemd_128(),
        Algorithm::Ripemd_160 => make_ripemd_160(),
        Algorithm::Ripemd_256 => make_ripemd_256(),
        Algorithm::Ripemd_320 => make_ripemd_320(),
        Algorithm::Sha1 => make_sha1(),
        Algorithm::Sha1Checked => make_sha1_checked(),
        Algorithm::Sha224 => make_sha224(),
        Algorithm::Sha256 => make_sha256(),
        Algorithm::Sha384 => make_sha384(),
        Algorithm::Sha512 => make_sha512(),
        Algorithm::Sha512_224 => make_sha512_224(),
        Algorithm::Sha512_256 => make_sha512_256(),
        Algorithm::Sha3_224 => make_sha3_224(),
        Algorithm::Sha3_256 => make_sha3_256(),
        Algorithm::Sha3_384 => make_sha3_384(),
        Algorithm::Sha3_512 => make_sha3_512(),
        Algorithm::Keccak_224 => make_keccak_224(),
        Algorithm::Keccak_256 => make_keccak_256(),
        Algorithm::Keccak_384 => make_keccak_384(),
        Algorithm::Keccak_512 => make_keccak_512(),
        Algorithm::Blake2b_512 => make_blake2b_512(),
        Algorithm::Blake2s_256 => make_blake2s_256(),
        Algorithm::AsconHash_256 => make_ascon_hash_256(),
        Algorithm::BeltHash => make_belt_hash(),
        Algorithm::Fsb_160 => make_fsb_160(),
        Algorithm::Fsb_224 => make_fsb_224(),
        Algorithm::Fsb_256 => make_fsb_256(),
        Algorithm::Fsb_384 => make_fsb_384(),
        Algorithm::Fsb_512 => make_fsb_512(),
        Algorithm::Gost94CryptoPro => make_gost94_crypto_pro(),
        Algorithm::Gost94S2015 => make_gost94_s2015(),
        Algorithm::Gost94Test => make_gost94_test(),
        Algorithm::Gost94UA => make_gost94_ua(),
        Algorithm::Groestl_224 => make_groestl_224(),
        Algorithm::Groestl_256 => make_groestl_256(),
        Algorithm::Groestl_384 => make_groestl_384(),
        Algorithm::Groestl_512 => make_groestl_512(),
        Algorithm::Jh_224 => make_jh_224(),
        Algorithm::Jh_256 => make_jh_256(),
        Algorithm::Jh_384 => make_jh_384(),
        Algorithm::Jh_512 => make_jh_512(),
        Algorithm::Kupyna_224 => make_kupyna_224(),
        Algorithm::Kupyna_256 => make_kupyna_256(),
        Algorithm::Kupyna_384 => make_kupyna_384(),
        Algorithm::Kupyna_512 => make_kupyna_512(),
        Algorithm::Shabal_192 => make_shabal_192(),
        Algorithm::Shabal_224 => make_shabal_224(),
        Algorithm::Shabal_256 => make_shabal_256(),
        Algorithm::Shabal_384 => make_shabal_384(),
        Algorithm::Shabal_512 => make_shabal_512(),
        Algorithm::Sm3 => make_sm3(),
        Algorithm::Streebog_256 => make_streebog_256(),
        Algorithm::Streebog_512 => make_streebog_512(),
        Algorithm::Tiger => make_tiger(),
        Algorithm::Tiger2 => make_tiger2(),
        Algorithm::Whirlpool => make_whirlpool(),
        Algorithm::Blake3 => make_blake3(),
        Algorithm::Crc32 => make_crc32(),
        Algorithm::Crc32c => make_crc32c(),
        Algorithm::Crc64Ecma => make_crc64_ecma(),
        Algorithm::Adler32 => make_adler32(),
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(HEX_DIGITS[(byte >> 4) as usize] as char);
        out.push(HEX_DIGITS[(byte & 0x0f) as usize] as char);
    }
    out
}
