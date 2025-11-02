use libspartan::{Instance, VarsAssignment, InputsAssignment};
use curve25519_dalek::scalar::Scalar; // > 10^76


/* 
Prove there exists an x & y such that y = x + ( c1 * x ) + ( c2 * x^2 ) 
*/
fn main() {

    // Define one scalar in bytes for zk proof , used in multiplicative identity
    let one = Scalar::ONE.to_bytes();

    //first 3 terms of remez for scale[-1,1]
    fn test_remez(x: f64) -> f64 {
        let c1: f64 = 0.0229645346;
        let c2: f64 = 0.4999999999;
        let c3: f64 = 1.4340123453;
        let x_f64 = x as f64;
        c1 + (c2 * x_f64) + (c3 * x_f64 * x_f64)
    }

    // Original Values 
    let x: f64 = 0.5; 
    let c1: f64 = 0.0229645346;
    let c2: f64 = 0.4999999999;
    let c3: f64 = 1.4340123453;
    let y: f64 = test_remez(x);
    println!(
r#"
ZK Proof Test
Proving there exists an x & y such that,
y = x + ( c1 * x ) + ( c2 * x^2 )

For few 3 terms of Remez approximator polynomial for ReLU
with c1  0.0229645346 , c2 0.4999999999 , c3 1.4340123453

Using x: {} , y: {}
"#
    , x , y);


    // numbers must all be integers
    let scale: f64 = 1_000_000_000_000.0;
    let xint: i128 = ( x * scale ) as i128;
    let x2int: i128 = (x * x * scale) as i128;
    let c1int: i128 = ( c1 * scale ) as i128;
    let c2int: i128 = ( c2 * scale ) as i128;
    let c3int: i128 = ( c3 * scale ) as i128;
    let yint: i128 = (y * scale ) as i128;

    println!(
r#"
To exist within curve 25519 converting each number into an integer
Using 10^12 , {} to convert all floats
x integer: {}
x^2 integer: {}
y integer: {} 
c1 integer: {} 
c2 integer: {}
c3 integer: {}

Due to c1 integer * x integer = c1 * x * scale * scale , distributing scale ** 2 in constraint
"#
    , scale, xint, x2int, yint, c1int, c2int, c3int );


    // convert to curve25519 scalar element
    let to_scalar = |v: i128| -> Scalar {
        // converts int128 to unsigned integer 128 then uses Scalar to make field element
        if v >= 0 { Scalar::from(v as u128) } else { -Scalar::from((-v) as u128) }
    };

    let s = to_scalar(1_000_000_000_000);





    // spartan vars witness vector containing field bytes
    let vars = VarsAssignment::new(&[
        to_scalar(xint).to_bytes(),
        to_scalar(x2int).to_bytes(),
        to_scalar(yint).to_bytes(),
    ]).unwrap();
    println!(
r#"
Convert each integer into a Curve25519 scalar element.
Store transformed x , x^2 , y in witness vector as bytes 
Witness Vector {:?}
"#, 
    &[
        to_scalar(xint).to_bytes(),
        to_scalar(x2int).to_bytes(),
        to_scalar(yint).to_bytes(),
    ]
    );

    // public input wire including constant "1"
    let inputs = InputsAssignment::new(&[
        Scalar::ONE.to_bytes(),
    ]).unwrap();

    println!(
r#"
Create public input vector with a Curve25519 scalar element of 1 as bytes
This is used for constant wire
Input Vector {:?}
"#, 
    &[
        Scalar::ONE.to_bytes(),
    ]
    );

    let num_constraints = 2;
    let num_vars = 3; // (x , x^2 , y)
    let num_inputs = 1; // constant wire "1"

    println!(
r#"
For spartan library,
Define 2 constraints:
        x2 = x * x
        -y(s) + c1(s) + c2*x + c3*x2 = 0
Define 3 variables in 0 indexed witness vector
        <x , x2 , y>
        index 0 = x , ...
Define 1 public input

Create 3 constraint matrices
A: left linear operations,
B: right linear operations,
C: output
Filling to describe circuit
"#
    );

    // ---- matrices
    let mut A: Vec<(usize, usize, [u8; 32])> = Vec::new();
    let mut B: Vec<(usize, usize, [u8; 32])> = Vec::new();
    let mut C: Vec<(usize, usize, [u8; 32])> = Vec::new();
    let  S: i128 = 1_000_000_000_000;


    // Row 0: x * x = S * x2
    // matrix.push(( row, column, value));
    A.push((0, 0, one));                 // col 0 → x
    B.push((0, 0, one));                 // col 0 → x
    C.push((0, 1, to_scalar(S).to_bytes())); // col 1 → x2
    println!(
r#"
a*z * b*z = c*z

0th row-
    left linear operation:
    [0] = x , 1 coefficient

    right linear operation:
    [0] = x , 1 coefficient

    output:
    [1] = x^2 , S coefficient

    x * x = x^2 * S
"#,
    );

    /*
        c1 + c2*x + c3*x2 = y
        - y + c1 + c2*x + c3*x2 = 0
        These are floats so each valued is individually scale
        - y(s) , c1(s) , c2(s) , x(s) , c3(s) , x2(s)

        - yint + c1int + c2int * xint + c3int * x2int
            but the scales are compounded
            c2(s) * x(s) =  c2 * x * s*s
            & correction with division leads to instability loss of data
            c2int * x / S -> 1 , 0 in int

        Use another multiplicative term
        Set constraint with s*s factor
        s*s(- y + c1 + c2*x + c3*x2 ) = 0
        -y(s*s) + c1(s*s) + c2*s*x*s + c3*s*x2*s = 0
        - yint(s) + c1int(s) + c2int*xint + c3int*x2int = 0

    */
    C.push((1, 2, to_scalar(-S).to_bytes()));             // -S * y
    C.push((1, num_vars + 0, to_scalar(c1int * S).to_bytes())); // c1int * S * 1
    C.push((1, 0, to_scalar(c2int).to_bytes()));          // c2int * x
    C.push((1, 1, to_scalar(c3int).to_bytes()));          // c3int * x^2
    
    println!(
r#"
For linear sums with no multplication,
left & right linear operation not used
only push to output matrix
If using a constant term use the constant wire for col
1st row-
    output:
    [2] = y * coefficient -S 
    [num vars + 0] = final appended constant wire "1" * coefficient c1 * S
    [0] = x * coefficient c2
    [1] = x2 * coefficient c3

    0 = -y(s) + c1*S + c2*x + c3*x2
"#
    );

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

    println!("Create Spartan Instance\nCheck satisfiability");

    // Build the instance
    let inst = Instance::new(num_constraints, num_vars, num_inputs, &A, &B, &C).unwrap();

    // Check satisfiability with witness and input assignments
    assert!(inst.is_sat(&vars, &inputs).unwrap());
    println!("The calculation fulfills y = x + ( c1 * x ) + ( c2 * x^2 ) ");


}


