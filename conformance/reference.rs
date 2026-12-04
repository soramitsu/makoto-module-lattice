//! Compare packed bytes and Rust module-lattice field decoding for 256 coefficients.
use hybrid_array::typenum::*;
use module_lattice::{DecodedValue, Elem, EncodingSize, byte_decode, byte_encode};
use std::io::{Read, Write};

module_lattice::define_field!(BaseField, u16, u32, u64, 3329);

// At width 16 the crate needs a field integer wider than its mask shift.
module_lattice::define_field!(WideField, u32, u64, u128, 8380417);

fn check_full_width(values: &DecodedValue<BaseField>) {
    let wide = DecodedValue::<WideField>::from_fn(|i| Elem::new(u32::from(values[i].0)));
    let bytes = byte_encode::<WideField, U16>(&wide);
    let decoded = byte_decode::<WideField, U16>(&bytes);
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(&bytes).unwrap();
    for v in decoded {
        stdout
            .write_all(&u16::try_from(v.0).unwrap().to_le_bytes())
            .unwrap();
    }
}

fn check<D: EncodingSize>(values: &DecodedValue<BaseField>) {
    let bytes = byte_encode::<BaseField, D>(values);
    let decoded = byte_decode::<BaseField, D>(&bytes);
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(&bytes).unwrap();
    for v in decoded {
        stdout.write_all(&v.0.to_le_bytes()).unwrap();
    }
}

fn main() {
    let mut src = Vec::new();
    std::io::stdin().read_to_end(&mut src).unwrap();
    assert_eq!(src.len() % 513, 0);
    for case in src.chunks_exact(513) {
        let mut vals = DecodedValue::<BaseField>::default();
        for (v, bytes) in vals.iter_mut().zip(case[1..].chunks_exact(2)) {
            *v = Elem::new(u16::from_le_bytes(bytes.try_into().unwrap()));
        }
        match case[0] {
            1 => check::<U1>(&vals),
            2 => check::<U2>(&vals),
            3 => check::<U3>(&vals),
            4 => check::<U4>(&vals),
            5 => check::<U5>(&vals),
            6 => check::<U6>(&vals),
            7 => check::<U7>(&vals),
            8 => check::<U8>(&vals),
            9 => check::<U9>(&vals),
            10 => check::<U10>(&vals),
            11 => check::<U11>(&vals),
            12 => check::<U12>(&vals),
            13 => check::<U13>(&vals),
            14 => check::<U14>(&vals),
            15 => check::<U15>(&vals),
            16 => check_full_width(&vals),
            _ => panic!("unsupported test width"),
        }
    }
}
