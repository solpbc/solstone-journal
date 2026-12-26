#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
"""Train, export, and evaluate the compact solstone OCR line-crop script classifier.

Architecture:
  - Input: RGB float32 NCHW [B, 3, 32, W], normalized to [-1, 1] via (px / 127.5) - 1.0
  - Backbone: 8-block depthwise-separable Conv2D (32->64->128->192) keeping horizontal
    stride at 4x (H=32->16->8->4->2, W->W/2->W/4) to preserve fine Hangul, Kana, and
    diacritic stroke structure across small UI fonts and vertical rotated crops.
  - Pooling: GlobalAvgPool + GlobalMaxPool + 2-head SpatialAttentionPool (768-d), trained
    with width-bucketed batches and exact valid-width masking so unpadded batch=1 inference
    matches training statistics without right-padding skew.
  - Output: 9-class probabilities (Softmax) over CLASSES (`"probs"`).
  - Size: 260,363 parameters (~1.05 MB FP32 ONNX).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import random
import statistics
import time
from collections import defaultdict
from pathlib import Path

import numpy as np
import onnx
import onnxruntime as ort
import torch
import torch.nn as nn
import torch.nn.functional as F
from PIL import Image, ImageFilter
from torch.utils.data import DataLoader, Dataset, Sampler

CLASSES = [
    "latin_num",
    "han",
    "ja_kana",
    "ko_hangul",
    "thai",
    "devanagari",
    "telugu",
    "burmese",
    "other",
]
NUM_CLASSES = len(CLASSES)
INPUT_HEIGHT = 32
MIN_WIDTH = 16
MAX_WIDTH = 1024


def resized_width_for(w_src: int, h_src: int) -> int:
    return max(MIN_WIDTH, min(MAX_WIDTH, math.ceil(INPUT_HEIGHT * w_src / max(1, h_src))))


def preprocess_pil(im: Image.Image) -> np.ndarray:
    """Exact preprocessing contract shared with Rust helper."""
    rgb = im.convert("RGB")
    w_src, h_src = rgb.size
    resized_w = resized_width_for(w_src, h_src)
    resized = rgb.resize((resized_w, INPUT_HEIGHT), Image.Resampling.BILINEAR)
    arr = np.asarray(resized, dtype=np.float32)
    arr = (arr / 127.5) - 1.0
    return arr.transpose(2, 0, 1)  # [3, 32, W]


class CropDataset(Dataset):
    def __init__(self, root: Path, meta_jsonl: Path, train: bool = False):
        self.root = root
        self.train = train
        self.rows = [
            json.loads(line)
            for line in meta_jsonl.read_text(encoding="utf-8").splitlines()
            if line.strip()
        ]
        self.est_widths = [resized_width_for(int(r["w"]), int(r["h"])) for r in self.rows]

    def __len__(self) -> int:
        return len(self.rows)

    def __getitem__(self, idx: int):
        row = self.rows[idx]
        im = Image.open(self.root / row["file"]).convert("RGB")
        if self.train:
            # On-the-fly vertical crop/pad jitter so the classifier is invariant across both
            # DBNet-tight (0px margin) and loose/blurred (25% margin) real detector crops.
            if random.random() < 0.50:
                w0, h0 = im.size
                if random.random() < 0.50 and h0 >= 14:
                    top = random.randint(0, max(1, int(h0 * 0.10)))
                    bot = random.randint(0, max(1, int(h0 * 0.10)))
                    if h0 - top - bot >= 10:
                        im = im.crop((0, top, w0, h0 - bot))
                else:
                    py = random.randint(1, max(2, int(h0 * 0.25)))
                    px = random.randint(0, max(1, int(h0 * 0.15)))
                    arr0 = np.asarray(im)
                    border = np.concatenate([arr0[0, :, :], arr0[-1, :, :]], axis=0)
                    bg = tuple(int(v) for v in np.median(border, axis=0))
                    padded = Image.new("RGB", (w0 + 2 * px, h0 + 2 * py), bg)
                    padded.paste(im, (px, py))
                    im = padded
            # On-the-fly low-DPI blur / downscale / contrast jitter for sharp domain generalization
            if random.random() < 0.20:
                w0, h0 = im.size
                sh = random.randint(10, 16)
                sw = max(8, round(w0 * sh / max(1, h0)))
                im = im.resize((sw, sh), Image.Resampling.BILINEAR).resize((w0, h0), Image.Resampling.BILINEAR)
            if random.random() < 0.22:
                im = im.filter(ImageFilter.GaussianBlur(random.uniform(0.3, 1.3)))
        x = preprocess_pil(im)
        if self.train and random.random() < 0.35:
            alpha = random.uniform(0.82, 1.18)
            beta = random.uniform(-0.12, 0.12)
            x = np.clip(x * alpha + beta, -1.0, 1.0)
        return torch.from_numpy(x), int(row["label_id"]), row["subtype"], row["font"]


class WidthBucketBatchSampler(Sampler[list[int]]):
    """Group similar-width crops together so mini-batch right-padding stays minimal."""

    def __init__(self, widths: list[int], batch_size: int, shuffle: bool = True, seed: int = 0):
        self.widths = widths
        self.batch_size = batch_size
        self.shuffle = shuffle
        self.seed = seed
        self.epoch = 0

    def __iter__(self):
        rng = random.Random(self.seed + self.epoch)
        self.epoch += 1
        if self.shuffle:
            # Add small random jitter to width keys so batches mix across epochs while staying width-tight
            order = sorted(range(len(self.widths)), key=lambda i: self.widths[i] + rng.uniform(-12.0, 12.0))
        else:
            order = sorted(range(len(self.widths)), key=lambda i: self.widths[i])
        batches = [order[i : i + self.batch_size] for i in range(0, len(order), self.batch_size)]
        if self.shuffle:
            rng.shuffle(batches)
        for b in batches:
            yield b

    def __len__(self) -> int:
        return math.ceil(len(self.widths) / self.batch_size)


def collate_var_width(batch):
    xs, ys, subtypes, fonts = zip(*batch)
    widths = [x.shape[2] for x in xs]
    max_w = ((max(widths) + 3) // 4) * 4
    padded = []
    for x in xs:
        w = x.shape[2]
        if w < max_w:
            bg = x[:, :, -1:].mean(dim=1, keepdim=True)
            pad = bg.expand(3, INPUT_HEIGHT, max_w - w)
            x = torch.cat([x, pad], dim=2)
        padded.append(x)
    return (
        torch.stack(padded, dim=0),
        torch.tensor(widths, dtype=torch.long),
        torch.tensor(ys, dtype=torch.long),
        list(subtypes),
        list(fonts),
    )


class DWSepBlock(nn.Module):
    def __init__(self, in_ch: int, out_ch: int, stride: int | tuple[int, int] = 1, residual: bool = False):
        super().__init__()
        self.residual = residual and (in_ch == out_ch) and (stride == 1 or stride == (1, 1))
        self.dw = nn.Conv2d(in_ch, in_ch, 3, stride=stride, padding=1, groups=in_ch, bias=False)
        self.bn1 = nn.BatchNorm2d(in_ch)
        self.pw = nn.Conv2d(in_ch, out_ch, 1, stride=1, padding=0, bias=False)
        self.bn2 = nn.BatchNorm2d(out_ch)

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        out = F.relu(self.bn1(self.dw(x)), inplace=True)
        out = self.bn2(self.pw(out))
        if self.residual:
            out = out + x
        return F.relu(out, inplace=True)


class ScriptClassifierNet(nn.Module):
    def __init__(self, num_classes: int = NUM_CLASSES):
        super().__init__()
        # Horizontal total stride = 4x (preserves fine Hangul/Kana/diacritic strokes).
        # Vertical total stride = 16x (32 -> 16 -> 8 -> 4 -> 2).
        self.stem = nn.Sequential(
            nn.Conv2d(3, 32, kernel_size=3, stride=2, padding=1, bias=False),
            nn.BatchNorm2d(32),
            nn.ReLU(inplace=True),
        )
        self.blocks = nn.Sequential(
            DWSepBlock(32, 64, stride=2),
            DWSepBlock(64, 64, stride=1, residual=True),
            DWSepBlock(64, 128, stride=(2, 1)),
            DWSepBlock(128, 128, stride=1, residual=True),
            DWSepBlock(128, 128, stride=1, residual=True),
            DWSepBlock(128, 192, stride=(2, 1)),
            DWSepBlock(192, 192, stride=1, residual=True),
            DWSepBlock(192, 192, stride=1, residual=True),
        )
        self.attn_conv = nn.Conv2d(192, 2, kernel_size=1, bias=True)
        self.head_bn = nn.BatchNorm1d(192 * 4)
        self.fc1 = nn.Linear(192 * 4, 128, bias=False)
        self.fc1_bn = nn.BatchNorm1d(128)
        self.drop = nn.Dropout(0.15)
        self.fc2 = nn.Linear(128, num_classes)

    def forward_logits(self, x: torch.Tensor, widths: torch.Tensor | None = None) -> torch.Tensor:
        feat = self.blocks(self.stem(x))  # [B, 192, H', W']
        b, c, h, w = feat.shape
        if widths is None:
            avg_p = feat.mean(dim=(2, 3))
            max_p = feat.amax(dim=(2, 3))
            attn_logits = self.attn_conv(feat).flatten(2)  # [B, 2, H'*W']
            attn_w = F.softmax(attn_logits, dim=2)
            attn_p = torch.bmm(attn_w, feat.flatten(2).transpose(1, 2)).reshape(b, 2 * c)
        else:
            # Exact valid-column mask matching unpadded batch=1 inference
            feat_w = torch.clamp((widths + 3) // 4, min=1, max=w)  # [B]
            col_idx = torch.arange(w, device=feat.device).unsqueeze(0)  # [1, W']
            valid = (col_idx < feat_w.unsqueeze(1)).unsqueeze(1).unsqueeze(1)  # [B, 1, 1, W']
            valid_f = valid.to(feat.dtype)
            denom = (valid_f.sum(dim=(2, 3)) * h).clamp(min=1.0)
            avg_p = (feat * valid_f).sum(dim=(2, 3)) / denom
            max_p = feat.masked_fill(~valid, -1e4).amax(dim=(2, 3))
            valid_flat = valid.expand(b, 1, h, w).flatten(2)  # [B, 1, H'*W']
            attn_logits = self.attn_conv(feat).flatten(2).masked_fill(~valid_flat, -1e4)
            attn_w = F.softmax(attn_logits, dim=2)
            attn_p = torch.bmm(attn_w, feat.flatten(2).transpose(1, 2)).reshape(b, 2 * c)
        pooled = self.head_bn(torch.cat([avg_p, max_p, attn_p], dim=1))
        h_out = F.relu(self.fc1_bn(self.fc1(pooled)), inplace=True)
        return self.fc2(self.drop(h_out))

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        return F.softmax(self.forward_logits(x, widths=None), dim=1)


def evaluate_torch(model: ScriptClassifierNet, loader: DataLoader, device: torch.device) -> dict:
    model.eval()
    cm = np.zeros((NUM_CLASSES, NUM_CLASSES), dtype=np.int64)
    subtype_ok: dict[str, int] = defaultdict(int)
    subtype_tot: dict[str, int] = defaultdict(int)
    with torch.no_grad():
        for x, widths, y, subtypes, _ in loader:
            x = x.to(device, non_blocking=True)
            widths = widths.to(device, non_blocking=True)
            probs = F.softmax(model.forward_logits(x, widths=widths), dim=1).cpu().numpy()
            preds = probs.argmax(axis=1)
            ys = y.numpy()
            for t, p, st in zip(ys, preds, subtypes):
                cm[t, p] += 1
                subtype_tot[st] += 1
                if t == p:
                    subtype_ok[st] += 1
    total = int(cm.sum())
    correct = int(np.trace(cm))
    per_class = {}
    for i, name in enumerate(CLASSES):
        row_sum = int(cm[i].sum())
        col_sum = int(cm[:, i].sum())
        tp = int(cm[i, i])
        per_class[name] = {
            "support": row_sum,
            "tp": tp,
            "recall": round(tp / max(1, row_sum), 5),
            "precision": round(tp / max(1, col_sum), 5),
        }
    per_subtype = {
        st: {
            "n": subtype_tot[st],
            "acc": round(subtype_ok[st] / max(1, subtype_tot[st]), 5),
        }
        for st in sorted(subtype_tot)
    }
    return {
        "total": total,
        "accuracy": round(correct / max(1, total), 5),
        "per_class": per_class,
        "per_subtype": per_subtype,
        "confusion_matrix": cm.tolist(),
    }


def verify_recipe_contract() -> None:
    """When running inside the repository, assert CLASSES and geometry match ../recipe.toml."""
    recipe_path = Path(__file__).resolve().parent.parent / "recipe.toml"
    if not recipe_path.is_file():
        return
    import tomllib

    recipe = tomllib.loads(recipe_path.read_text(encoding="utf-8"))
    sc = recipe["models"]["script_classifier"]
    settings = recipe["settings"]
    assert sc["classes"] == CLASSES, f"CLASSES drift vs recipe.toml: {sc['classes']} != {CLASSES}"
    assert sc["output_name"] == "probs", f"unexpected output_name: {sc['output_name']}"
    assert settings["script_classifier_input_height"] == INPUT_HEIGHT
    assert settings["script_classifier_min_width"] == MIN_WIDTH
    assert settings["script_classifier_max_width"] == MAX_WIDTH


def export_and_verify_onnx(model: ScriptClassifierNet, onnx_path: Path) -> dict:
    verify_recipe_contract()
    model_cpu = model.to("cpu").eval()
    dummy = torch.randn(1, 3, INPUT_HEIGHT, 256)
    torch.onnx.export(
        model_cpu,
        dummy,
        str(onnx_path),
        export_params=True,
        opset_version=17,
        do_constant_folding=True,
        input_names=["input"],
        output_names=["probs"],
        dynamic_axes={"input": {0: "batch", 3: "width"}, "probs": {0: "batch"}},
        dynamo=False,
    )
    onnx_model = onnx.load(str(onnx_path))
    onnx.checker.check_model(onnx_model)

    opts = ort.SessionOptions()
    opts.intra_op_num_threads = 1
    opts.inter_op_num_threads = 1
    sess = ort.InferenceSession(str(onnx_path), opts, providers=["CPUExecutionProvider"])
    max_diffs = {}
    for w in (16, 48, 128, 256, 512, 1024):
        rng = np.random.default_rng(w)
        arr = rng.uniform(-1.0, 1.0, size=(1, 3, INPUT_HEIGHT, w)).astype(np.float32)
        with torch.no_grad():
            pt_out = model_cpu(torch.from_numpy(arr)).numpy()
        (ort_out,) = sess.run(None, {"input": arr})
        diff = float(np.max(np.abs(pt_out - ort_out)))
        assert diff < 1e-4, f"ONNX parity mismatch at width={w}: {diff}"
        max_diffs[str(w)] = diff

    sha = hashlib.sha256(onnx_path.read_bytes()).hexdigest()
    return {
        "bytes": onnx_path.stat().st_size,
        "sha256": sha,
        "ort_version": ort.__version__,
        "parity_max_abs_diff": max_diffs,
    }


def benchmark_ort_cpu(onnx_path: Path, data_root: Path, meta_jsonl: Path, max_crops: int = 500) -> dict:
    """Measure exact single-thread ORT CPU latency and verify ORT predictions on unpadded crops."""
    opts = ort.SessionOptions()
    opts.intra_op_num_threads = 1
    opts.inter_op_num_threads = 1
    sess = ort.InferenceSession(str(onnx_path), opts, providers=["CPUExecutionProvider"])
    rows = [
        json.loads(line)
        for line in meta_jsonl.read_text(encoding="utf-8").splitlines()
        if line.strip()
    ]
    cm = np.zeros((NUM_CLASSES, NUM_CLASSES), dtype=np.int64)
    ko_false_on_zh = 0
    zh_total = 0
    ko_false_on_en = 0
    en_total = 0
    lat_ms = []
    warm = np.zeros((1, 3, INPUT_HEIGHT, 256), dtype=np.float32)
    for _ in range(10):
        sess.run(None, {"input": warm})

    # Deterministically shuffle across all 9 classes so the latency sample covers every script.
    timed_indices = list(range(len(rows)))
    random.Random(20261226).shuffle(timed_indices)
    timed_set = set(timed_indices[:max_crops])

    for idx, row in enumerate(rows):
        im = Image.open(data_root / row["file"]).convert("RGB")
        x = preprocess_pil(im)[None, ...]
        t0 = time.perf_counter()
        (probs,) = sess.run(None, {"input": x})
        dt = (time.perf_counter() - t0) * 1000.0
        if idx in timed_set:
            lat_ms.append(dt)
        pred = int(probs[0].argmax())
        true = int(row["label_id"])
        cm[true, pred] += 1
        if row["label"] == "han":
            zh_total += 1
            if CLASSES[pred] == "ko_hangul":
                ko_false_on_zh += 1
        elif row["label"] == "latin_num":
            en_total += 1
            if CLASSES[pred] == "ko_hangul":
                ko_false_on_en += 1

    per_class = {}
    for i, name in enumerate(CLASSES):
        rs = int(cm[i].sum())
        cs = int(cm[:, i].sum())
        tp = int(cm[i, i])
        per_class[name] = {
            "support": rs,
            "tp": tp,
            "recall": round(tp / max(1, rs), 5),
            "precision": round(tp / max(1, cs), 5),
        }
    return {
        "n_eval": len(rows),
        "accuracy": round(int(np.trace(cm)) / max(1, len(rows)), 5),
        "per_class": per_class,
        "ko_false_rate_on_han": round(ko_false_on_zh / max(1, zh_total), 5),
        "ko_false_rate_on_latin_num": round(ko_false_on_en / max(1, en_total), 5),
        "confusion_matrix": cm.tolist(),
        "latency_cpu_1thread_ms": {
            "n": len(lat_ms),
            "median": round(statistics.median(lat_ms), 4),
            "mean": round(statistics.mean(lat_ms), 4),
            "p95": round(float(np.percentile(lat_ms, 95)), 4),
            "p99": round(float(np.percentile(lat_ms, 99)), 4),
        },
    }


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--data-dir", type=Path, required=True)
    ap.add_argument("--out-dir", type=Path, required=True)
    ap.add_argument("--epochs", type=int, default=30)
    ap.add_argument("--batch-size", type=int, default=64)
    ap.add_argument("--lr", type=float, default=2e-3)
    ap.add_argument("--seed", type=int, default=20261226)
    args = ap.parse_args()

    random.seed(args.seed)
    np.random.seed(args.seed)
    torch.manual_seed(args.seed)
    torch.cuda.manual_seed_all(args.seed)

    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    args.out_dir.mkdir(parents=True, exist_ok=True)

    train_ds = CropDataset(args.data_dir, args.data_dir / "train.jsonl", train=True)
    val_ds = CropDataset(args.data_dir, args.data_dir / "val.jsonl", train=False)
    train_sampler = WidthBucketBatchSampler(train_ds.est_widths, args.batch_size, shuffle=True, seed=args.seed)
    val_sampler = WidthBucketBatchSampler(val_ds.est_widths, args.batch_size, shuffle=False, seed=args.seed)
    train_loader = DataLoader(
        train_ds,
        batch_sampler=train_sampler,
        num_workers=4,
        pin_memory=True,
        collate_fn=collate_var_width,
    )
    val_loader = DataLoader(
        val_ds,
        batch_sampler=val_sampler,
        num_workers=4,
        pin_memory=True,
        collate_fn=collate_var_width,
    )

    model = ScriptClassifierNet(NUM_CLASSES).to(device)
    n_params = sum(p.numel() for p in model.parameters())
    print(f"ScriptClassifierNet params={n_params:,} device={device}", flush=True)

    opt = torch.optim.AdamW(model.parameters(), lr=args.lr, weight_decay=2e-4)
    warmup = torch.optim.lr_scheduler.LinearLR(opt, start_factor=0.1, end_factor=1.0, total_iters=1)
    cosine = torch.optim.lr_scheduler.CosineAnnealingLR(opt, T_max=max(1, args.epochs - 1), eta_min=1e-5)
    sched = torch.optim.lr_scheduler.SequentialLR(opt, schedulers=[warmup, cosine], milestones=[1])
    criterion = nn.CrossEntropyLoss(label_smoothing=0.01)

    best_val_acc = -1.0
    best_pt = args.out_dir / "best.pt"
    history = []
    t_start = time.time()
    use_bf16 = device.type == "cuda"

    for epoch in range(1, args.epochs + 1):
        model.train()
        loss_sum = 0.0
        n_seen = 0
        for x, widths, y, _, _ in train_loader:
            x = x.to(device, non_blocking=True)
            widths = widths.to(device, non_blocking=True)
            y = y.to(device, non_blocking=True)
            opt.zero_grad(set_to_none=True)
            with torch.amp.autocast("cuda", dtype=torch.bfloat16, enabled=use_bf16):
                logits = model.forward_logits(x, widths=widths)
                loss = criterion(logits, y)
            loss.backward()
            torch.nn.utils.clip_grad_norm_(model.parameters(), 2.0)
            opt.step()
            loss_sum += float(loss.item()) * len(y)
            n_seen += len(y)
        sched.step()
        val_res = evaluate_torch(model, val_loader, device)
        row = {
            "epoch": epoch,
            "train_loss": round(loss_sum / max(1, n_seen), 5),
            "val_acc": val_res["accuracy"],
            "ko_recall": val_res["per_class"]["ko_hangul"]["recall"],
            "ja_recall": val_res["per_class"]["ja_kana"]["recall"],
            "han_recall": val_res["per_class"]["han"]["recall"],
            "elapsed_s": round(time.time() - t_start, 1),
        }
        history.append(row)
        print(json.dumps(row), flush=True)
        if epoch == 1 and val_res["accuracy"] < 0.35:
            raise RuntimeError(f"Training failed to converge in epoch 1: {row}")
        if val_res["accuracy"] > best_val_acc:
            best_val_acc = val_res["accuracy"]
            torch.save(model.state_dict(), best_pt)

    model.load_state_dict(torch.load(best_pt, map_location="cpu", weights_only=True))
    onnx_path = args.out_dir / "script_classifier.onnx"
    export_info = export_and_verify_onnx(model, onnx_path)
    print("ONNX export:", json.dumps(export_info), flush=True)

    seen_eval = benchmark_ort_cpu(onnx_path, args.data_dir, args.data_dir / "test_seen_fonts.jsonl")
    holdout_eval = benchmark_ort_cpu(onnx_path, args.data_dir, args.data_dir / "test_holdout_fonts.jsonl")

    report = {
        "classes": CLASSES,
        "input_height": INPUT_HEIGHT,
        "min_width": MIN_WIDTH,
        "max_width": MAX_WIDTH,
        "params": n_params,
        "seed": args.seed,
        "epochs": args.epochs,
        "best_val_acc": best_val_acc,
        "history": history,
        "onnx": export_info,
        "test_seen_fonts": seen_eval,
        "test_holdout_fonts": holdout_eval,
    }
    (args.out_dir / "train_report.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print("SEEN FONTS acc:", seen_eval["accuracy"], "ko_rec:", seen_eval["per_class"]["ko_hangul"]["recall"], "ja_rec:", seen_eval["per_class"]["ja_kana"]["recall"], "lat_ms:", seen_eval["latency_cpu_1thread_ms"], flush=True)
    print("HOLDOUT FONTS acc:", holdout_eval["accuracy"], "ko_rec:", holdout_eval["per_class"]["ko_hangul"]["recall"], "ja_rec:", holdout_eval["per_class"]["ja_kana"]["recall"], "lat_ms:", holdout_eval["latency_cpu_1thread_ms"], flush=True)


if __name__ == "__main__":
    main()
