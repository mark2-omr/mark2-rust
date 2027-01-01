# Mark2 Sample Data (English)

An English sample dataset (50 scans) for testing Mark2's mark recognition, handwritten digit recognition, multiple answers, blank responses, uncertain digits, and scan errors.

The handwritten digits feature Western handwriting styles—such as crossed `7`s, serifed and hooked `1`s, looped `2`s, flat-top `3`s, open-top `4`s, and forward-slanted strokes.

## Files

| Path | Description |
| --- | --- |
| `sheet.pdf` | Printable mark sheet form (A4, 1 page) |
| `layout.xlsx` | Mark2 layout spreadsheet (9 questions: 4 single-choice, 2 multiple-choice, 3 digit boxes) |
| `images/image_001.jpg` – `image_050.jpg` | 50 scanned images (150 DPI grayscale JPEG) |

## Questions (`layout.xlsx`)

| No | Question | Type | Description |
| --- | --- | --- | --- |
| 1 | Q1 Age (tens digit) | `2` (Digit) | Handwritten digit (0–9) |
| 2 | Q1 Age (ones digit) | `2` (Digit) | Handwritten digit (0–9) |
| 3 | Q2 What is your gender? | `1` (Mark) | Single choice (1–3) |
| 4 | Q3 What is your occupation? (Select all that apply) | `3` (Multiple) | Multiple choice (1–8; multiple marks are normal) |
| 5 | Q4 Which school district do you live in? | `1` (Mark) | Single choice (1–6) |
| 6 | Q5 How long have you lived in Defrag Town? | `1` (Mark) | Single choice (1–6) |
| 7 | Q6 Which areas should Defrag Town prioritize? (Select all that apply) | `3` (Multiple) | Multiple choice (1–6; multiple marks are normal) |
| 8 | Q7 Livability score of Defrag Town (0-9) | `2` (Digit) | Handwritten digit (0–9) |
| 9 | Q8 Would you like to continue living in Defrag Town? | `1` (Mark) | Single choice (1–5) |

## Test Cases (50 Scans)

| Files | Count | Test Case |
| --- | --- | --- |
| `image_001.jpg` – `image_032.jpg` | 32 | Normal responses (all digits `0`–`9`, multiple answers on Q3 & Q6, plus accidental double-marks on `image_015.jpg` Q2 and `image_028.jpg` Q8) |
| `image_033.jpg` – `image_041.jpg` | 9 | Blank responses (blank mark questions, blank 1-digit & 2-digit boxes, and `image_037.jpg` with a stray dust speck inside a blank digit box) |
| `image_042.jpg` – `image_047.jpg` | 6 | Uncertain handwritten digits yielding 2 candidates (`1;7`, `9;4`, `5;3`, `6;5`) |
| `image_048.jpg` | 1 | 90° rotated landscape scan, which is turned upright and recognized |
| `image_049.jpg` | 1 | Recognition error: folded top-right corner missing the registration square |
| `image_050.jpg` | 1 | Recognition error: severe perspective / keystone skew |
