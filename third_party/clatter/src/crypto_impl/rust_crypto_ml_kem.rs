//! ML-KEM implementation by RustCrypto: https://github.com/RustCrypto/KEMs

use core::convert::Infallible;
use ml_kem::Decapsulate;
use ml_kem::DecapsulationKey;
use ml_kem::Encapsulate;
use ml_kem::EncapsulationKey;
#[allow(deprecated)]
use ml_kem::ExpandedKeyEncoding;
use ml_kem::KeyExport;
use ml_kem::kem::Kem as _;
use zeroize::Zeroize;

use crate::KeyPair;
use crate::bytearray::ByteArray;
use crate::bytearray::SensitiveByteArray;
use crate::error::KemError;
use crate::traits::CryptoComponent;
use crate::traits::Kem;
use crate::traits::Rng;

// Preserve Clatter's original caller-supplied CSPRNG across the rand_core API change.
struct RngAdapter<'a, R>(&'a mut R);

impl<R: Rng> rand_core_10::TryRng for RngAdapter<'_, R> {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        Ok(self.0.next_u32())
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        Ok(self.0.next_u64())
    }

    fn try_fill_bytes(&mut self, out: &mut [u8]) -> Result<(), Self::Error> {
        self.0.fill_bytes(out);
        Ok(())
    }
}

impl<R: Rng> rand_core_10::TryCryptoRng for RngAdapter<'_, R> {}

/// ML-KEM-512 KEM implementation
#[derive(Clone)]
pub struct MlKem512;
/// ML-KEM-768 KEM implementation
#[derive(Clone)]
pub struct MlKem768;
/// ML-KEM-1024 KEM implementation
#[derive(Clone)]
pub struct MlKem1024;

impl CryptoComponent for MlKem512 {
    fn name() -> &'static str {
        "MLKEM512"
    }
}

impl CryptoComponent for MlKem768 {
    fn name() -> &'static str {
        "MLKEM768"
    }
}

impl CryptoComponent for MlKem1024 {
    fn name() -> &'static str {
        "MLKEM1024"
    }
}

macro_rules! impl_ml_kem {
    ($ml_kem:ty, $params:ty, $sk:expr, $pk:expr, $ct:expr) => {
        impl Kem for $ml_kem {
            #[cfg(feature = "alloc")]
            type SecretKey = SensitiveByteArray<crate::bytearray::HeapArray<$sk>>;
            #[cfg(not(feature = "alloc"))]
            type SecretKey = SensitiveByteArray<[u8; $sk]>;

            #[cfg(feature = "alloc")]
            type PubKey = crate::bytearray::HeapArray<$pk>;
            #[cfg(not(feature = "alloc"))]
            type PubKey = [u8; $pk];

            #[cfg(feature = "alloc")]
            type Ct = crate::bytearray::HeapArray<$ct>;
            #[cfg(not(feature = "alloc"))]
            type Ct = [u8; $ct];

            type Ss = SensitiveByteArray<[u8; 32]>;

            fn genkey_rng<R: Rng>(
                rng: &mut R,
            ) -> crate::error::KemResult<crate::KeyPair<Self::PubKey, Self::SecretKey>> {
                let (dk, ek) = <$params>::generate_keypair_from_rng(&mut RngAdapter(rng));
                // Keep the existing expanded key representation and zeroize its temporary copy.
                #[allow(deprecated)]
                let mut encoded = dk.to_expanded_bytes();
                let secret = Self::SecretKey::from_slice(encoded.as_slice());
                encoded.zeroize();
                Ok(KeyPair {
                    public: Self::PubKey::from_slice(&ek.to_bytes().as_slice()),
                    secret,
                })
            }

            fn encapsulate<R: Rng>(
                pk: &[u8],
                rng: &mut R,
            ) -> crate::error::KemResult<(Self::Ct, Self::Ss)> {
                let ek =
                    EncapsulationKey::<$params>::new(pk.try_into().map_err(|_| KemError::Input)?)
                        .map_err(|_| KemError::Input)?;
                let (ct, mut ss) = ek.encapsulate_with_rng(&mut RngAdapter(rng));
                let res = (
                    ByteArray::from_slice(ct.as_slice()),
                    SensitiveByteArray::from_slice(ss.as_slice()),
                );
                ss.zeroize();
                Ok(res)
            }

            fn decapsulate(ct: &[u8], sk: &[u8]) -> crate::error::KemResult<Self::Ss> {
                #[allow(deprecated)]
                let dk = DecapsulationKey::<$params>::from_expanded_bytes(
                    sk.try_into().map_err(|_| KemError::Input)?,
                )
                .map_err(|_| KemError::Input)?;
                let ct_arr = ct.try_into().map_err(|_| KemError::Input)?;
                let mut ss = dk.decapsulate(ct_arr);
                let result = SensitiveByteArray::from_slice(ss.as_slice());
                ss.zeroize();
                Ok(result)
            }
        }
    };
}

impl_ml_kem!(MlKem512, ml_kem::MlKem512, 1632, 800, 768);
impl_ml_kem!(MlKem768, ml_kem::MlKem768, 2400, 1184, 1088);
impl_ml_kem!(MlKem1024, ml_kem::MlKem1024, 3168, 1568, 1568);
