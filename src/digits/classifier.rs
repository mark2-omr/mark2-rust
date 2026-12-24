//! Runs the mnist-12 model of the ONNX Model Zoo (see README.md in this folder), a small
//! convolutional neural network.

/// The width and height of the input image
pub const SIZE: usize = 28;

/// The image is row by row, from 0 (paper) to 1 (ink).
pub type Input = [f32; SIZE * SIZE];

const DIGITS: usize = 10;
const KERNEL_SIZE: usize = 5;
const KERNEL_AREA: usize = KERNEL_SIZE * KERNEL_SIZE;
const CHANNELS_1: usize = 8;
const CHANNELS_2: usize = 16;
const POOLED_AREA: usize = 4 * 4;

struct Model {
    kernels_1: [f32; CHANNELS_1 * KERNEL_AREA],
    bias_1: [f32; CHANNELS_1],
    kernels_2: [f32; CHANNELS_2 * CHANNELS_1 * KERNEL_AREA],
    bias_2: [f32; CHANNELS_2],
    dense_weights: [f32; CHANNELS_2 * POOLED_AREA * DIGITS],
    dense_bias: [f32; DIGITS],
}

static MODEL: Model = {
    let file = include_bytes!("mnist-12.bin");
    let (kernels_1, position) = read_floats(file, 0);
    let (bias_1, position) = read_floats(file, position);
    let (kernels_2, position) = read_floats(file, position);
    let (bias_2, position) = read_floats(file, position);
    let (dense_weights, position) = read_floats(file, position);
    let (dense_bias, position) = read_floats(file, position);
    assert!(position == file.len());
    Model {
        kernels_1,
        bias_1,
        kernels_2,
        bias_2,
        dense_weights,
        dense_bias,
    }
};

const fn read_floats<const N: usize>(file: &[u8], mut position: usize) -> ([f32; N], usize) {
    let mut values = [0.0; N];
    let mut i = 0;
    while i < N {
        values[i] = f32::from_le_bytes([
            file[position],
            file[position + 1],
            file[position + 2],
            file[position + 3],
        ]);
        position += 4;
        i += 1;
    }
    (values, position)
}

/// Returns the probability of each digit.
pub fn classify(image: &Input) -> [f32; DIGITS] {
    let scores = scores(image);
    let max = scores.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let exps = scores.map(|score| (score - max).exp());
    let sum = exps.iter().map(|&exp| f64::from(exp)).sum::<f64>() as f32;
    exps.map(|exp| exp / sum)
}

/// The output of the model before softmax.
pub fn scores(image: &Input) -> [f32; DIGITS] {
    let layer_1 = max_pool(
        &convolve(image, SIZE, &MODEL.kernels_1, &MODEL.bias_1),
        SIZE,
        2,
    );
    let layer_2 = max_pool(
        &convolve(&layer_1, SIZE / 2, &MODEL.kernels_2, &MODEL.bias_2),
        SIZE / 2,
        3,
    );

    let mut scores = MODEL.dense_bias;
    for (value, weights) in layer_2
        .iter()
        .zip(MODEL.dense_weights.as_chunks::<DIGITS>().0)
    {
        for (score, weight) in scores.iter_mut().zip(weights) {
            *score += value * weight;
        }
    }
    scores
}

/// Convolution that keeps the size (zero padding), followed by ReLU.
fn convolve(input: &[f32], size: usize, kernels: &[f32], bias: &[f32]) -> Vec<f32> {
    const PADDING: usize = KERNEL_SIZE / 2;
    let area = size * size;
    let input_channels = input.len() / area;
    let mut output = vec![0.0; bias.len() * area];

    let kernels = kernels.chunks_exact(input_channels * KERNEL_AREA);
    for ((plane, &bias), kernels) in output.chunks_exact_mut(area).zip(bias).zip(kernels) {
        plane.fill(bias);
        for (input, kernel) in input
            .chunks_exact(area)
            .zip(kernels.as_chunks::<KERNEL_AREA>().0)
        {
            for (k, &weight) in kernel.iter().enumerate() {
                // The part of the plane whose pixels have the input for this weight inside of the
                // image
                let (kernel_x, kernel_y) = (k % KERNEL_SIZE, k / KERNEL_SIZE);
                let part = |k: usize| PADDING.saturating_sub(k)..size - k.saturating_sub(PADDING);
                let columns = part(kernel_x);
                for y in part(kernel_y) {
                    let source =
                        (y + kernel_y - PADDING) * size + columns.start + kernel_x - PADDING;
                    let target = &mut plane[y * size..][columns.clone()];
                    for (output, input) in target.iter_mut().zip(&input[source..]) {
                        *output += weight * input;
                    }
                }
            }
        }
        for value in plane {
            *value = value.max(0.0);
        }
    }
    output
}

fn max_pool(input: &[f32], size: usize, pool: usize) -> Vec<f32> {
    let pooled_size = size / pool;
    let mut output = Vec::new();
    for plane in input.chunks_exact(size * size) {
        for y in 0..pooled_size {
            for x in 0..pooled_size {
                let rows = plane.chunks_exact(size).skip(y * pool).take(pool);
                output.push(
                    rows.flat_map(|row| &row[x * pool..][..pool])
                        .copied()
                        .fold(0.0, f32::max),
                );
            }
        }
    }
    output
}
