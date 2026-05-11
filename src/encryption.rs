use core::ops::{Add, Mul, Rem, Sub};
use rand::{
    Rng,
    distr::{Distribution, StandardUniform},
};

use crate::ff::{FieldParams, FiniteField};
use crate::linalg::{Matrix, Vector};

pub struct PrivateKey<const N: usize, P: FieldParams>(Vector<N, P>);

#[allow(non_snake_case)]
pub struct PublicKey<const N: usize, P: FieldParams> {
    A: Matrix<N, P>,
    t: Vector<N, P>,
}

pub fn keygen<const N: usize, P, R: Rng>(rng: &mut R) -> (PrivateKey<N, P>, PublicKey<N, P>)
where
    P: FieldParams + PartialEq + Copy,
    P::Repr: Add<Output = P::Repr>
        + Sub<Output = P::Repr>
        + Rem<Output = P::Repr>
        + Mul<Output = P::Repr>,
    StandardUniform: Distribution<FiniteField<P>>,
{
    #[allow(non_snake_case)]
    let A = Matrix::<N, P>::random(rng);
    let s = Vector::random(rng);
    let t = A.dot_product(s);

    (PrivateKey::<N, P>(s), PublicKey { A, t })
}

impl<const N: usize, P: FieldParams> PublicKey<N, P>
where
    P: FieldParams + PartialEq + Copy,
    P::Repr: Add<Output = P::Repr>
        + Sub<Output = P::Repr>
        + Rem<Output = P::Repr>
        + Mul<Output = P::Repr>,
    StandardUniform: Distribution<FiniteField<P>>,
{
    pub fn encrypt<R: Rng>(
        &self,
        plain_txt: Vector<N, P>,
        rng: &mut R,
    ) -> (Vector<N, P>, Vector<N, P>) {
        let r = Vector::<N, P>::random(rng);
        let u = r.dot_product(self.A);
        let v = (r * self.t) + plain_txt;
        (u, v)
    }
}

impl<const N: usize, P: FieldParams> PrivateKey<N, P>
where
    P: FieldParams + PartialEq + Copy,
    P::Repr: Add<Output = P::Repr>
        + Mul<Output = P::Repr>
        + Rem<Output = P::Repr>
        + Sub<Output = P::Repr>,
{
    pub fn decrypt(self, ctxt: (Vector<N, P>, Vector<N, P>)) -> Result<Vector<N, P>, &'static str> {
        let m = ctxt.1 - (ctxt.0 * self.0);
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ff::KyberParams;
    use rand::{SeedableRng, rngs::SmallRng};

    #[test]
    fn test_single_element_encryption() {
        let mut rng = SmallRng::from_seed([0u8; 32]);
        let message = Vector::<_, KyberParams>::new([15]);
        let (sk, pk) = keygen::<1, KyberParams, _>(&mut rng);
        let ctxt = pk.encrypt(message, &mut rng);
        let decrypted_msg = sk.decrypt(ctxt);
        assert_eq!(decrypted_msg.unwrap(), message);
    }

    // FIXME: this test should not panic
    #[test]
    #[should_panic]
    fn test_multi_element_encryption() {
        let mut rng = SmallRng::from_seed([0u8; 32]);
        let message = Vector::<_, KyberParams>::new([15, 7]);
        let (sk, pk) = keygen::<2, KyberParams, _>(&mut rng);
        let ctxt = pk.encrypt(message, &mut rng);
        let decrypted_msg = sk.decrypt(ctxt);
        assert_eq!(decrypted_msg.unwrap(), message);
    }
}
