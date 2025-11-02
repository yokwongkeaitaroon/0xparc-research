## Polynomial Computation Zero Knowledge Proof

### Dependencies

- Followed research paper's method of version control for Spartan : commit latest copy of the spartan repo in nested adjacent folder , add spartan spec to Cargo.toml , cargo build adds to Cargo.lock

### ZK Proof

Zero knowledge proof of computation that's the 3 terms of Remez approximator for values [-1,1]

$$
y = f(x) = 0.0229645346 + 0.4999999999\cdot x + 1.4340123453\cdot x^2
$$

> Statement: "There exists an x such that y = f(x)"

#### Arithmetic Equality Constraints

_We don't have any copy constraint in this._

##### Main Circuit Variables

- **witness** , hidden knowledge , secret input - _x_
  - Prover knows this
- **instance** , public input , provable statement - _y_
  - Verifier learns this

##### Witness Variables

Variables that are 'witnesses' , private , set by prover

- $x$
- $x^2$
- $y$

##### Instance Variables

Hard coded except for public input

- $1$
- $c_1$
- $c_2$
- $c_3$

##### Arithmetic Constraints

$x^2 = x \cdot x$
$y = c_1 + c_2 \cdot x + c_3 \cdot x^2$

- Coefficients are hardcoded in circuit/code
- $y$ and $x$ are hidden values

##### Witness Vectors

$[x,x^2,y]$

- accumulates private variables to satisfy constraints during execution
- no other variables / copies

##### R1CS Instance

- Implemented with a public input wire of "1" to use as a constant
- 3 matrices: left, right, output
  - use row indexes to denote constraints
  - multiple pushes to a matrix, index denote a linear combination ie $a + b + c$
  - left, right matrix pushes denote an element wise product
