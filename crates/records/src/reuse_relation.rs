use bulletproofs::{BulletproofGens, PedersenGens, RangeProof};
use curve25519_dalek::{
    ristretto::{CompressedRistretto, RistrettoPoint},
    scalar::Scalar,
};
use merlin::Transcript;
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelationProof {
    pub auxiliary: Vec<String>,
    pub boolean_proof: String,
    pub integer_proof: String,
}

#[derive(Clone)]
pub(crate) struct Relation {
    pub weights: [u64; 2],
    pub delta: [u32; 2],
    pub threshold: u32,
    pub high: u32,
    pub trigger: Option<usize>,
    pub anomaly: bool,
    pub review: bool,
    pub high_guard: bool,
}

#[derive(Clone)]
struct Term {
    point: RistrettoPoint,
    witness: Option<(i128, Scalar)>,
}
fn scalar(value: i128) -> Scalar {
    let mut bytes = [0u8; 32];
    bytes[..16].copy_from_slice(&value.unsigned_abs().to_le_bytes());
    let s = Scalar::from_bytes_mod_order(bytes);
    if value < 0 { -s } else { s }
}
impl Term {
    fn constant(value: i128) -> Self {
        Self {
            point: scalar(value) * PedersenGens::default().B,
            witness: Some((value, Scalar::ZERO)),
        }
    }
    fn add(&self, other: &Self) -> Self {
        Self {
            point: self.point + other.point,
            witness: self
                .witness
                .zip(other.witness)
                .map(|((a, x), (b, y))| (a + b, x + y)),
        }
    }
    fn scale(&self, k: i128) -> Self {
        Self {
            point: scalar(k) * self.point,
            witness: self.witness.map(|(v, r)| (v * k, r * scalar(k))),
        }
    }
    fn sub(&self, other: &Self) -> Self {
        self.add(&other.scale(-1))
    }
}

struct Circuit {
    proving: bool,
    auxiliary: Vec<String>,
    cursor: usize,
    bits: Vec<Term>,
    integers: Vec<Term>,
}
impl Circuit {
    fn allocate(&mut self, value: Option<i128>) -> Result<Term, String> {
        let term = if self.proving {
            let v = value.ok_or("missing circuit witness")?;
            let mut random = [0u8; 64];
            OsRng.fill_bytes(&mut random);
            let r = Scalar::from_bytes_mod_order_wide(&random);
            let point = PedersenGens::default().commit(scalar(v), r);
            self.auxiliary
                .push(hex::encode(point.compress().as_bytes()));
            Term {
                point,
                witness: Some((v, r)),
            }
        } else {
            let p = self
                .auxiliary
                .get(self.cursor)
                .ok_or("missing auxiliary commitment")?;
            Term {
                point: point(p)?,
                witness: None,
            }
        };
        self.cursor += 1;
        Ok(term)
    }
    fn bit(&mut self, term: &Term) {
        self.bits.push(term.clone());
        self.bits.push(Term::constant(1).sub(term));
    }
    fn zero(&mut self, term: &Term) {
        self.integers.push(term.clone());
        self.integers.push(term.scale(-1));
    }
    fn bound(&mut self, term: &Term, max: i128) {
        self.integers.push(term.clone());
        self.integers.push(Term::constant(max).sub(term));
    }
    fn nonnegative(&mut self, term: &Term) -> Result<(), String> {
        let value = term.witness.map(|(v, _)| v);
        if value.is_some_and(|v| !(0..(1i128 << 96)).contains(&v)) {
            return Err("non-positive margin or value outside declared 96-bit relation".into());
        }
        let lo = self.allocate(value.map(|v| v & ((1i128 << 48) - 1)))?;
        let hi = self.allocate(value.map(|v| v >> 48))?;
        self.bound(&lo, (1i128 << 48) - 1);
        self.bound(&hi, (1i128 << 48) - 1);
        self.zero(&term.sub(&lo).sub(&hi.scale(1i128 << 48)));
        Ok(())
    }
    fn and(&mut self, a: &Term, b: &Term) -> Result<Term, String> {
        let z = self.allocate(a.witness.zip(b.witness).map(|((x, _), (y, _))| x * y))?;
        self.bit(&z);
        self.bit(&a.add(b).sub(&z.scale(2)));
        Ok(z)
    }
    fn decompose(&mut self, r: &Term) -> Result<Vec<Term>, String> {
        let mut bits = Vec::new();
        let mut sum = Term::constant(0);
        for i in 0..16 {
            let bit = self.allocate(r.witness.map(|(v, _)| (v >> i) & 1))?;
            self.bit(&bit);
            sum = sum.add(&bit.scale(1 << i));
            bits.push(bit);
        }
        let zero = r.sub(&sum);
        self.bits.push(zero.clone());
        self.bits.push(zero.scale(-1));
        Ok(bits)
    }
    fn square(&mut self, bits: &[Term]) -> Result<Term, String> {
        let mut result = Term::constant(0);
        for i in 0..16 {
            result = result.add(&bits[i].scale(1 << (2 * i)));
            for j in i + 1..16 {
                result = result.add(&self.and(&bits[i], &bits[j])?.scale(1 << (i + j + 1)));
            }
        }
        Ok(result)
    }
    fn product(&mut self, a: &[Term], b: &[Term]) -> Result<Term, String> {
        let mut result = Term::constant(0);
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                result = result.add(&self.and(x, y)?.scale(1 << (i + j)));
            }
        }
        Ok(result)
    }
}
fn point(encoded: &str) -> Result<RistrettoPoint, String> {
    CompressedRistretto(crate::decode::<32>(encoded)?)
        .decompress()
        .ok_or("invalid relation point".into())
}
pub(crate) fn ceil_sqrt(n: u128) -> u128 {
    let (mut lo, mut hi) = (0, 1u128 << 64);
    while lo + 1 < hi {
        let mid = (lo + hi) / 2;
        if mid <= n / mid {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo + u128::from(lo * lo != n)
}
fn build(c: &mut Circuit, r: &[Term; 4], p: &Relation) -> Result<(), String> {
    if p.weights.contains(&0)
        || p.weights.iter().sum::<u64>() > 1_000_000
        || p.delta.iter().any(|v| *v > 40000)
        || p.delta == [0, 0]
        || p.threshold == 0
        || p.threshold > 40000
        || p.high > 40000
        || p.trigger.is_some_and(|v| v > 1)
    {
        return Err("invalid complete relation configuration".into());
    }
    let w = p.weights.map(i128::from);
    let total = w[0] + w[1];
    let m = w[0] * i128::from(p.delta[0]) + w[1] * i128::from(p.delta[1]);
    for x in r {
        c.bound(x, 40000);
    }
    for i in 0..2 {
        let delta = r[i + 2].sub(&r[i]);
        c.bound(
            &Term::constant(i128::from(p.delta[i])).add(&delta),
            2 * i128::from(p.delta[i]),
        );
    }
    let s = r[0].scale(w[0]).add(&r[1].scale(w[1]));
    let tw = Term::constant(i128::from(p.threshold) * total);
    let margin = if p.anomaly { s.sub(&tw) } else { tw.sub(&s) };
    c.nonnegative(&margin.sub(&Term::constant(m + 1)))
        .map_err(|e| format!("P1 strict margin refusal: {e}"))?;
    let a = c.decompose(&r[0])?;
    let b = c.decompose(&r[1])?;
    let aa = c.square(&a)?;
    let bb = c.square(&b)?;
    let ab = c.product(&a, &b)?;
    let variance_numerator = aa.add(&bb).sub(&ab.scale(2)).scale(w[0] * w[1]);
    let ss = aa
        .scale(w[0] * w[0])
        .add(&bb.scale(w[1] * w[1]))
        .add(&ab.scale(2 * w[0] * w[1]));
    let drift = i128::from(p.delta[0]) + i128::from(p.delta[1]);
    let k = ceil_sqrt((w[0] * w[1] * drift * drift) as u128) as i128;
    let offset = m + 2 * k;
    let quadratic_margin = if p.review {
        variance_numerator
            .scale(4)
            .sub(&ss)
            .sub(&s.scale(2 * offset))
            .sub(&Term::constant(offset * offset + 1))
    } else {
        c.nonnegative(&s.sub(&Term::constant(offset + 1)))
            .map_err(|e| format!("P2 nonnegative comparison-side refusal: {e}"))?;
        ss.sub(&s.scale(2 * offset))
            .add(&Term::constant(offset * offset - 1))
            .sub(&variance_numerator.scale(4))
    };
    c.nonnegative(&quadratic_margin)
        .map_err(|e| format!("P2 strict/touching margin refusal: {e}"))?;
    let (reported, movement) = if let Some(i) = p.trigger {
        (r[i].clone(), i128::from(p.delta[i]))
    } else {
        let quotient = c.allocate(s.witness.map(|(v, _)| v / total))?;
        let remainder = c.allocate(s.witness.map(|(v, _)| v % total))?;
        c.bound(&quotient, 40000);
        c.bound(&remainder, total - 1);
        c.zero(&s.sub(&quotient.scale(total)).sub(&remainder));
        (quotient, (m + total - 1) / total)
    };
    let h = Term::constant(i128::from(p.high));
    let guard_margin = if p.high_guard {
        reported.sub(&h)
    } else {
        h.sub(&reported)
    };
    c.nonnegative(&guard_margin.sub(&Term::constant(movement + 1)))
        .map_err(|e| format!("P3 strict margin refusal: {e}"))?;
    Ok(())
}
fn generators(bits: usize) -> &'static BulletproofGens {
    static BITS: OnceLock<BulletproofGens> = OnceLock::new();
    static WIDE: OnceLock<BulletproofGens> = OnceLock::new();
    if bits == 8 {
        BITS.get_or_init(|| BulletproofGens::new(8, 4096))
    } else {
        WIDE.get_or_init(|| BulletproofGens::new(64, 128))
    }
}
fn transcript(context: &[u8], bits: usize) -> Transcript {
    let mut t = Transcript::new(b"verifiable-adam/complete-exact-reuse/v1");
    t.append_message(b"public-statement", context);
    t.append_u64(b"range-bits", bits as u64);
    t
}
fn prove_ranges(mut terms: Vec<Term>, context: &[u8], bits: usize) -> Result<String, String> {
    terms.resize(terms.len().next_power_of_two(), Term::constant(0));
    let mut values = Vec::new();
    let mut blinds = Vec::new();
    for term in &terms {
        let (v, r) = term.witness.ok_or("missing range witness")?;
        if v < 0 || (bits < 64 && v >= 1 << bits) || v > i128::from(u64::MAX) {
            return Err("false range/circuit constraint".into());
        }
        values.push(v as u64);
        blinds.push(r);
    }
    let (proof, commitments) = RangeProof::prove_multiple(
        generators(bits),
        &PedersenGens::default(),
        &mut transcript(context, bits),
        &values,
        &blinds,
        bits,
    )
    .map_err(|e| e.to_string())?;
    if commitments != terms.iter().map(|t| t.point.compress()).collect::<Vec<_>>() {
        return Err("derived relation commitment mismatch".into());
    }
    Ok(hex::encode(proof.to_bytes()))
}
fn verify_ranges(
    mut terms: Vec<Term>,
    encoded: &str,
    context: &[u8],
    bits: usize,
) -> Result<(), String> {
    if encoded.len() > 16384 {
        return Err("oversized range proof".into());
    }
    terms.resize(terms.len().next_power_of_two(), Term::constant(0));
    RangeProof::from_bytes(&hex::decode(encoded).map_err(|_| "malformed range proof")?)
        .map_err(|e| e.to_string())?
        .verify_multiple(
            generators(bits),
            &PedersenGens::default(),
            &mut transcript(context, bits),
            &terms.iter().map(|t| t.point.compress()).collect::<Vec<_>>(),
            bits,
        )
        .map_err(|e| e.to_string())
}
pub(crate) fn prove(
    points: &[String; 4],
    witnesses: &[(u32, Scalar); 4],
    relation: &Relation,
    context: &[u8],
) -> Result<RelationProof, String> {
    let mut terms = Vec::new();
    for (encoded, (v, r)) in points.iter().zip(witnesses) {
        let point = point(encoded)?;
        if point != PedersenGens::default().commit(Scalar::from(u64::from(*v)), *r) {
            return Err("witness does not open authenticated relation input".into());
        }
        terms.push(Term {
            point,
            witness: Some((i128::from(*v), *r)),
        });
    }
    let mut c = Circuit {
        proving: true,
        auxiliary: vec![],
        cursor: 0,
        bits: vec![],
        integers: vec![],
    };
    build(
        &mut c,
        &terms.try_into().map_err(|_| "input count")?,
        relation,
    )?;
    Ok(RelationProof {
        auxiliary: c.auxiliary,
        boolean_proof: prove_ranges(c.bits, context, 8)?,
        integer_proof: prove_ranges(c.integers, context, 64)?,
    })
}
pub(crate) fn verify(
    points: &[String; 4],
    proof: &RelationProof,
    relation: &Relation,
    context: &[u8],
) -> Result<(), String> {
    if proof.auxiliary.len() > 600 {
        return Err("oversized relation circuit".into());
    }
    let terms: Vec<_> = points
        .iter()
        .map(|p| {
            point(p).map(|point| Term {
                point,
                witness: None,
            })
        })
        .collect::<Result<_, _>>()?;
    let mut c = Circuit {
        proving: false,
        auxiliary: proof.auxiliary.clone(),
        cursor: 0,
        bits: vec![],
        integers: vec![],
    };
    build(
        &mut c,
        &terms.try_into().map_err(|_| "input count")?,
        relation,
    )?;
    if c.cursor != c.auxiliary.len() {
        return Err("unexpected auxiliary relation points".into());
    }
    verify_ranges(c.bits, &proof.boolean_proof, context, 8)?;
    verify_ranges(c.integers, &proof.integer_proof, context, 64)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boolean_range_constraints_force_actual_products() {
        for a in 0..=1 {
            for b in 0..=1 {
                for z in 0..=1 {
                    let residual = a + b - 2 * z;
                    assert_eq!((0..=1).contains(&residual), z == a * b);
                }
            }
        }
    }
    #[test]
    fn ceiling_square_root_preserves_outward_bound_at_adjacent_units() {
        for n in [
            0,
            1,
            2,
            3,
            4,
            999998,
            999999,
            1000000,
            1000001,
            6_400_000_000_000_000_000_000u128,
        ] {
            let k = ceil_sqrt(n);
            assert!(k * k >= n);
            assert!(k == 0 || (k - 1) * (k - 1) < n);
        }
    }
}
