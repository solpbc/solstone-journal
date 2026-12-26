# solstone OCR line-script classifier

A compact ONNX image classifier that identifies the writing script of a single detected text-line crop so `solstone-screen-ocr-helper` can dispatch each line to the matching recognizer without disturbing lines in other scripts on the same screen.

## Model details

- **Model file:** [`../models/script_classifier.onnx`](../models/script_classifier.onnx)
- **Format:** ONNX opset 17, FP32 (`1,052,232` bytes, `260,363` parameters)
- **SHA-256:** `db33b4b47be6558385451d48e233c97cd351d48dc3c390ced126cee9e6504acd`
- **Architecture:** 8-block depthwise-separable Conv2D backbone (`32 -> 64 -> 128 -> 192` channels, `4x` horizontal downsampling and `16x` vertical downsampling) followed by global average pooling, global max pooling, 2-head spatial attention pooling, and a 2-layer BatchNorm MLP ending in softmax.
- **Training setup:** Trained from scratch for 30 epochs (seed `20261226`, width-bucketed batches with exact valid-width masking and online vertical crop/pad jitter) on `108,000` synthetic training crops (`12,000` per class, mixing tight ink-bounded and padded crops), selected on `10,800` validation crops (`1,200` per class).

## Input and output contract

- **Input (`"input"`):** `float32` NCHW tensor `[B, 3, 32, W]`, where `W = ceil(32 * w_src / h_src)` clamped to `[16, 1024]`, RGB pixels normalized as `(px / 127.5) - 1.0`.
- **Output (`"probs"`):** `float32` tensor `[B, 9]` containing post-softmax probabilities (consumers must not apply a second softmax).
- **Classes (index `0..8`):** `["latin_num", "han", "ja_kana", "ko_hangul", "thai", "devanagari", "telugu", "burmese", "other"]`.
- **Pinned route threshold (`recipe.toml`):** `0.6` (staged for line-script routing; not yet wired in `worker.rs`). When line-script routing is active, if the top predicted class probability is below this threshold or no installed routed pack claims that class, the line stays on the default recognizer.

## License

The model, this card and [sources.json](sources.json) use the [Apache License 2.0](LICENSE). [generate.py](generate.py) and [train.py](train.py) are [AGPL-3.0-only](../LICENSE). See [NOTICE](NOTICE) for attribution.

## Training data

We trained this model from scratch on synthetic images of text lines. It doesn't start from another model's weights.

| Source | Creator | License, checked 2026-12-26 | How we used it |
|---|---|---|---|
| [FineWeb-2](https://huggingface.co/datasets/HuggingFaceFW/fineweb-2/tree/af9c13333eb981300149d5ca60a8e9d659b276b9) | Hugging Face | [ODC-By 1.0](https://opendatacommons.org/licenses/by/1-0/) | We took short excerpts from the training files for Korean, Japanese, Chinese, Thai, Hindi, Telugu, Burmese, Spanish, French, German, Indonesian, Arabic, Russian, Tamil and Greek, skipped pages from Wikipedia and Wikimedia, and rendered the excerpts into images. The use of this dataset is also subject to [Common Crawl's Terms of Use](https://commoncrawl.org/terms-of-use). |
| [Asian Language Treebank (ALT)](https://huggingface.co/datasets/mutiyama/alt/tree/afbd92e198bbcf17f660e03076fd2938f5a4bbb2/alt-parallel) | NICT | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) | We took short excerpts from the English, Japanese and Burmese sentences in the training split, which are English Wikinews sentences and their translations, and rendered them into images. |
| [Synthetic lines](generate.py) | sol pbc | Original material | We generated identifiers, numbers, dates, paths, code-like strings and simple shapes, and combined some of them with words from the two datasets. |

[sources.json](sources.json) lists every dataset file and font. We used the fonts only to render the images.

## Evaluation

All measurements below ran on single-threaded ONNX Runtime `1.31.0` CPU at the pinned route threshold `0.6`.

### Summary metrics (threshold `0.6`)

| Evaluation set | Sample count | Key metrics at threshold `0.6` |
|---|---|---|
| Real `detector.onnx` + `TextCroppingProcessor::new(true)` crops on clean synthetic screens | `907` matched lines (`110..647` px wide, median `291` px, p95 `437` px) | `ko_hangul` recall `100.0%` (`367/367`), `ko_mixed_ascii` recall `100.0%` (`107/107`), `ja_kana` recall `100.0%` (`330/330`, including `48/48` vertical), `han` false routing `0.0%` (`0/64` into `ko_hangul` or any routed script), `latin_num` false routing `0.0%` (`0/146` into `ko_hangul` or any routed script). |
| Real `detector.onnx` + `TextCroppingProcessor::new(true)` crops on blurred synthetic screens (`0.65x` downscale-upscale, `0.85` px Gaussian blur) | `918` matched lines (`9..650` px wide, median `290` px, p95 `439` px) | `ko_hangul` recall `100.0%` (`368/368`), `ko_mixed_ascii` recall `100.0%` (`107/107`), horizontal `ja_kana` recall `100.0%` (`282/282`), overall `ja_kana` recall `97.94%` (`333/340`; `51/58` vertical vs `48` matched vertical lines on clean screens, with blurred crop widths down to `9` px), `han` false routing `0.0%` (`0/64` into `ko_hangul` or any routed script), `latin_num` false routing `0.0%` (`0/146` into `ko_hangul` or any routed script). |
| Held-out font split (`test_holdout_fonts`; unseen fonts for 8 classes, training-font fallback on `other` text and `ko_hanja`) | `10,800` crops (`1,200` per class) | Argmax accuracy `96.57%`. At `0.6`: `ko_hangul` recall `97.50%` (`ko_mixed_ascii` `98.67%`, `ko_short` `95.74%`), `ja_kana` recall `93.92%` (`95.50%` argmax), `han` false Korean routing `0.17%` (`2/1200`) and false any routed script (`ja_kana`..`burmese`) `1.33%` (`16/1200`), `latin_num` false Korean routing `0.25%` (`3/1200`) and false any routed script `2.17%` (`26/1200`). |
| Extra-blurred held-out stress (`han`, `latin_num`) | `1,200` each | `han` false Korean routing `0.75%` (`9/1200`) and false any routed script `2.25%` (`27/1200`); `latin_num` false Korean routing `0.17%` (`2/1200`) and false any routed script `3.00%` (`36/1200`). |

### Latency (1-thread ONNX Runtime `1.31.0` CPU)

| Dataset | Host CPU | Measured crops | Median | Mean | p95 | p99 |
|---|---|---|---|---|---|---|
| Real detector crops (clean synthetic screens) | AMD EPYC 9R45 | `907` | `0.61 ms` | `0.64 ms` | `0.89 ms` | `1.18 ms` |
| Real detector crops (blurred synthetic screens) | AMD EPYC 9R45 | `918` | `0.57 ms` | `0.59 ms` | `0.85 ms` | `1.05 ms` |
| Held-out font crops (shuffled 9-class sample) | AMD EPYC 7R13 | `500` | `0.64 ms` | `0.73 ms` | `1.55 ms` | `2.20 ms` |

### Real detector-crop confusion matrices (threshold `0.6`, rows = true, cols = predicted or `<0.6` fallback)

Clean screens (`907` matched crops):

| True \ Pred (`>= 0.6`) | `latin_num` | `han` | `ja_kana` | `ko_hangul` | `thai` | `devanagari` | `telugu` | `burmese` | `other` | `<0.6` | Recall |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `latin_num` | 146 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 100.0% |
| `han` | 0 | 64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 100.0% |
| `ja_kana` | 0 | 0 | 330 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 100.0% |
| `ko_hangul` | 0 | 0 | 0 | 367 | 0 | 0 | 0 | 0 | 0 | 0 | 100.0% |

Blurred screens (`918` matched crops):

| True \ Pred (`>= 0.6`) | `latin_num` | `han` | `ja_kana` | `ko_hangul` | `thai` | `devanagari` | `telugu` | `burmese` | `other` | `<0.6` | Recall |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `latin_num` | 146 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 100.0% |
| `han` | 0 | 64 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 100.0% |
| `ja_kana` | 0 | 3 | 333 | 0 | 1 | 0 | 0 | 0 | 0 | 3 | 97.94% |
| `ko_hangul` | 0 | 0 | 0 | 368 | 0 | 0 | 0 | 0 | 0 | 0 | 100.0% |

### Held-out font confusion matrix (`test_holdout_fonts`, threshold `0.6`, rows = true, cols = predicted or `<0.6` fallback; unseen fonts for 8 classes, training-font fallback on `other` text and `ko_hanja`)

| True \ Pred (`>= 0.6`) | `latin_num` | `han` | `ja_kana` | `ko_hangul` | `thai` | `devanagari` | `telugu` | `burmese` | `other` | `<0.6` | Recall |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `latin_num` | 1060 | 7 | 3 | 3 | 16 | 0 | 3 | 1 | 8 | 99 | 88.33% |
| `han` | 1 | 1148 | 11 | 2 | 1 | 1 | 1 | 0 | 0 | 35 | 95.67% |
| `ja_kana` | 2 | 32 | 1127 | 1 | 0 | 0 | 0 | 0 | 3 | 35 | 93.92% |
| `ko_hangul` | 2 | 6 | 0 | 1170 | 1 | 1 | 0 | 1 | 0 | 19 | 97.50% |
| `thai` | 12 | 0 | 0 | 0 | 1129 | 0 | 0 | 4 | 3 | 52 | 94.08% |
| `devanagari` | 0 | 0 | 1 | 1 | 1 | 1176 | 0 | 1 | 0 | 20 | 98.00% |
| `telugu` | 0 | 0 | 1 | 0 | 2 | 1 | 1103 | 31 | 2 | 60 | 91.92% |
| `burmese` | 6 | 2 | 0 | 6 | 1 | 1 | 0 | 1154 | 2 | 28 | 96.17% |
| `other` | 15 | 0 | 1 | 0 | 5 | 0 | 0 | 2 | 1149 | 28 | 95.75% |

## Known limits

- **Inline Hanja inside a Korean line:** When a single detected line mixes Hangul with inline Chinese characters (Hanja), the classifier predicts `ko_hangul`, so under line-script routing with a Korean pack active the whole line routes to the Korean recognizer. Because the Korean pack dictionary covers Hangul and ASCII rather than broad Hanja, inline Hanja glyphs inside a Hangul line may drop or misread; pure Chinese or Japanese lines on the same screen are classified separately (`han` / `ja_kana`) and remain on the default recognizer unless a matching routed pack is installed.
- **Very short mixed-script snippets and blurred vertical fragments:** 2-to-3 character crops that mix one kana glyph with Kanji, decorative Han display fonts under heavy blur, or detector-split fragments of blurred vertical columns have lower confidence and more often fall back below `0.6` or misclassify into another script (see the confusion matrices above).
- **Vertical text orientation:** Vertical lines are expected to be pre-rotated 90 degrees counter-clockwise (matching the helper's crop orientation stage) before classification.

## Reproducing

See [`sources.json`](sources.json), [`generate.py`](generate.py), and [`train.py`](train.py):

```sh
python3 generate.py --sources sources.json --cache-dir /tmp/sc-cache --out-dir /tmp/sc-data \
  --train-per-class 12000 --val-per-class 1200 --test-per-class 1200 --holdout-per-class 1200
python3 train.py --data-dir /tmp/sc-data --out-dir /tmp/sc-out --epochs 30 --batch-size 64 --lr 2e-3
```
