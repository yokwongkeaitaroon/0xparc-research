use libspartan::{Instance, VarsAssignment, InputsAssignment};
use curve25519_dalek::scalar::Scalar; // > 10^76

// convert to curve25519 scalar element
fn to_scalar_i128(v: i128) -> Scalar {
     // converts int128 to unsigned integer 128 then uses Scalar to make field element
    if v >= 0 { Scalar::from(v as u128) } else { -Scalar::from((-v) as u128) }
}

/* 
Prove there exists an a , b , c such that < a , b > = c
*/
fn main() {

    // ---- matrices unsigned positive 32 bit
    let mut A: Vec<(usize, usize, [u8; 32])> = Vec::new();
    let mut B: Vec<(usize, usize, [u8; 32])> = Vec::new();
    let mut C: Vec<(usize, usize, [u8; 32])> = Vec::new();
    let one = Scalar::ONE.to_bytes();
    let neg_one = (-Scalar::ONE).to_bytes();

    let a: Vec<i128> = vec![3, 5, 7, 11];
    let b: Vec<i128> = vec![2, 4, 6, 8];
    let n = a.len();
    let c: i128 = 156;
    let one_int : i128 = 1;

    let num_inputs = 1;
    // public input wire including constant "1"
    let inputs = InputsAssignment::new(&[ Scalar::ONE.to_bytes() ]).unwrap();

    // variables vector
    let num_vars = 3 * n + 1; // a ... , b ... , t (a*b) ... , c 
    let mut vars_bytes: Vec<[u8; 32]> = Vec::with_capacity(num_vars);
    for &xi in &a { vars_bytes.push(to_scalar_i128(xi).to_bytes()); }
    for &xi in &b { vars_bytes.push(to_scalar_i128(xi).to_bytes()); }
    for i in 0..n {
        let prod = (a[i] * b[i] );
        vars_bytes.push(to_scalar_i128(prod).to_bytes());
    }
    vars_bytes.push(to_scalar_i128(c).to_bytes());
    let vars = VarsAssignment::new(&vars_bytes).unwrap();

    let num_constraints = n + 1;
    let col_a = |i| i;
    let col_b = |i| n + i;
    let col_t = |i| 2*n + i;
    let col_c = 3*n;

    for i in 0..n {
        A.push( (i, col_a(i), one) );
        B.push( (i, col_b(i), one) );
        C.push( (i, col_t(i), one) );

    }

    let row_sum = n;
    for i in 0..n {
        C.push( (row_sum, col_t(i), one));
    }
    C.push((row_sum, col_c, neg_one));


    println!("A matrix entries:");
    for (row, col, val) in &A {
        println!("  Row {}, Col {}: {:?}", row, col, val);
    }

    println!("B matrix entries:");
    for (row, col, val) in &B {
        println!("  Row {}, Col {}: {:?}", row, col, val);
    }

    println!("C matrix entries:");
    for (row, col, val) in &C {
        println!("  Row {}, Col {}: {:?}", row, col, val);
    }

    println!("Create Spartan Instance\n");
    // Build the instance
    let inst = Instance::new(num_constraints, num_vars, num_inputs, &A, &B, &C).unwrap();
    println!("Check satisfiability with witness and input assignments\n");
    // Check satisfiability with witness and input assignments
    assert!(inst.is_sat(&vars, &inputs).unwrap());
    println!("The calculation fulfills <a,b>=c ");


}

