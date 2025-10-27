// imports for an instance
use libspartan::{Instance, VarsAssignment, InputsAssignment};

fn main() {

    // Original Values 
    // secret values
     let x: f64 = 2.0;
     let x_squared: f64 = x.pow(2);

    // coefficients
     let c1: f64 = 0.0229645346;
     let c2: f64 = 0.4999999999;
     let c3: 64 = 1.4340123453;

     let scale: f64 = 100000000000.0; // make floats integers
    // zk Snarks work with integers
    // Scale Values

    // secret values
    let xint: i64 = (x * scale) as i64;
    let x_squared_int: i64 = xint.pow(2) as i64; // x^2 is scaled by scale^2

    // coefficients
    let c1int: i64 = ( c1 * scale ) as i64;
    let c2int: i64 = ( c2 * scale ) as i64;
    let c3int: i64 = ( c3 * scale ) as i64;

    // witness vector
    let mut witness = vec![xint, x_squared_int];

    // Create Rank-1 Constraint System , used as circuit builder
    
    // Constraints
    //  (left) * (right) = (output)
    
    // Create Circuit Builder
    // new r1cs system( number constaints ,
    //  number variables , number public input variables 
    // , A Matrix each row encodes left linear combination of each constraint
    // , B matrix encodes right linear combination of each constraint
    // , C encodes output linear combination  )

        // .unwrap() gives value or gives error
    // let inst_1 = Instance::new(num_cons_1,
    //      num_vars_1, num_inputs_1, 
    //      &A1, &B1, &C1).unwrap();

    


}
