use libspartan::{Instance, VarsAssignment, InputsAssignment};
use curve25519_dalek::scalar::Scalar;

// convert to curve25519 scalar element
fn to_scalar_i128(v: i128) -> Scalar {
    if v >= 0 {
        Scalar::from(v as u128)
    } else {
        -Scalar::from((-v) as u128)
    }
}

fn to_scalar_i32(v: i32) -> Scalar {
    if v >= 0 {
        Scalar::from(v as u32)
    } else {
        -Scalar::from((-v) as u32)
    }
}

fn to_scalar_i64(v: i64) -> Scalar {
    if v >= 0 {
        Scalar::from(v as u64)
    } else {
        -Scalar::from((-v) as u64)
    }
}

fn get_max_decimals_places(nums: &[f64]) -> usize {
    let mut max_decimals = 0;
    for &num in nums {
        if num == 0.0 { continue; }
        let s = format!("{:.15}", num);
        if let Some(dot_index) = s.find('.') {
            let decimal_part = &s[dot_index + 1..]; // Slice after decimal
            let trimmed = decimal_part.trim_end_matches('0'); // Trim trailing zeros
            max_decimals = std::cmp::max(trimmed.len(), max_decimals);
        }
    }
    max_decimals.max(1)  // default 1

}

fn get_min_scale_factor(nums: &[f64]) -> i64 {
    let max_places = get_max_decimals_places(nums);
    10i64.pow(max_places as u32)
}

/// Build a Spartan instance that proves: there exists secret x and t
/// such that t = sum_i x_i * p_i, where p is public.
fn main() {
    // ---- matrices unsigned positive 32 bit
    let mut A: Vec<(usize, usize, [u8; 32])> = Vec::new();
    let mut B: Vec<(usize, usize, [u8; 32])> = Vec::new();
    let mut C: Vec<(usize, usize, [u8; 32])> = Vec::new();
    let one = Scalar::ONE.to_bytes();
    let neg_one = (-Scalar::ONE).to_bytes();

    // Secret x (witness)
    let far: f64 = 0.025;
    let br: f64 = 0.02500;
    let scale = get_min_scale_factor(&[far, br]);
    println!("scale used: {}" , scale);

    let farint: i128 = (far * scale as f64).round() as i128;
    let brint: i128 = (br * scale as f64).round() as i128;

    let vars = VarsAssignment::new(&[
        to_scalar_i128(farint).to_bytes(),
        to_scalar_i128(brint).to_bytes(),
    ]).unwrap();
    let num_vars = 2;

    let inputs = InputsAssignment::new(&[
        Scalar::ONE.to_bytes(),
    ]).unwrap();
    let num_inputs = 1; // first input variable after witness variables

    // Constraint: A = variables[0] * B = constant 1 = C = variables[1]
    let num_constraints = 1;
    // push( constraint row , variables/input column , coefficient value );
    A.push( (0, 0, one) ); // Ax = (witnessvector[0]=far) * 1
    B.push( (0, num_vars + 0, one) ); // Bx = (witnessvector[num_vars]="1") * 1
    C.push( (0, 1, one) ); // Cx = (witnessvector[1] = br) * 1

    let inst = Instance::new(num_constraints, num_vars, num_inputs, &A, &B, &C).unwrap();
    assert!(inst.is_sat(&vars, &inputs).unwrap());
    println!("Spartan instance satisfied: far = br");
}