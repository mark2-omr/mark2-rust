# Handwritten digit recognition

`mod.rs` finds the digit in an answer box, and `classifier.rs` recognizes it with the weights in `mnist-12.bin`.

## Model

`mnist-12.bin` is the file of the same name in [Mark2](https://github.com/mark2-omr/Mark2) (`Mark2Worker/Digits/`). It contains the weights of `mnist-12.onnx` from the [ONNX Model Zoo](https://github.com/onnx/models/tree/main/validated/vision/classification/mnist), a convolutional neural network trained with CNTK on the MNIST dataset. The values are unchanged; only the file format differs. The README of the original describes how the file was made.

- License: the ONNX Model Zoo is under the Apache License 2.0 (see `LICENSE`), and the README of the model states MIT.

The file is the following initializers of the model in this order, as little-endian 32-bit floats:

| Initializer | Shape | Use |
| --- | --- | --- |
| `Parameter5` | 8 x 1 x 5 x 5 | Kernels of the first convolution |
| `Parameter6` | 8 | Bias of the first convolution |
| `Parameter87` | 16 x 8 x 5 x 5 | Kernels of the second convolution |
| `Parameter88` | 16 | Bias of the second convolution |
| `Parameter193` | 256 x 10 | Weights of the dense layer |
| `Parameter194` | 10 | Bias of the dense layer |
