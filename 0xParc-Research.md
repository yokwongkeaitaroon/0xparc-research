# Abstract

In current private inference systems language and vision models can
generate outputs to encrypted inputs. Using probabilistic verificaiton
methods we assess the ability to generate zero knowledge proofs proving
model computations within inference generation. During inference the
servcice also generates a proof of its operations.

# Introduction

The main challenges in generating proofs for encrypted data inferences
include the computational cost and lack of viable methods.

# Related Works

Proofs for matrix multiplication have been assessed in these works.

# Programmable Cryptography

## Homomorphic Encryption

# Private Inference Architecture

## Encoder Transformer Model

BERT-Tiny is an Encoder only model that can be used for classification.

### Softmax

We use the square and normalize method for softmax approximation and use
a low degree polynomial for the exponential function.

### ReLU

We use a Chebyshev's polynomial for estimating ReLU.

### LayerNorm

# Proofs of Private Inference

We test individual layers execution using privacy preserving methods
while generating verification of outputs.

## Matrix Multiplication

We leverage Frievald's algorithm for matrix multiplication.

## Activation Functions

### Softmax

### ReLU

We select a vector from the input tensor for a layer and calculate the
expected output and its dot product. After the layer computation we then
choose the same vector and compare its dot product. This confirms the
computation with a error.

### LayerNorm

## Fitting Within a zk Proof

# Results

Our system was able to generate a proof for an inference using this much
time and memory.

# Experiments

# Conclusion

We show how proofs can be created on small language model outputs for
encrypted data.

# References
