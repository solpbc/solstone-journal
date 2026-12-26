// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Timing adapted in C++ by sol pbc from Transformers cohere_asr_v2 (Apache-2.0).
// Copyright 2026 Cohere and the HuggingFace Inc. team. All rights reserved.
// Both heads use a single encoder pass. Output units are 10 ms frames.
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <limits>
#include <vector>

constexpr int blank = 14964;
constexpr double bad = -std::numeric_limits<double>::infinity();

extern "C" int align_words(const float* logits, const float* edges, int frames,
                           const int* labels, const int* ends, int words, int* output) noexcept try {
  if (frames <= 0 || frames > 3002 || words < 1 || words > 752) return -1;
  const int n = ends[words-1], rows = (frames+7)/8;
  if (n < words || n > 2*rows) return -2;
  int need = n;
  for (int i=0; i<n; ++i) {
    if (labels[i]<0 || labels[i]>=blank) return -3;
    if (i && labels[i-1]==labels[i]) ++need;
  }
  if (need > 2*rows) return -4;
  const int split = need > rows ? 2 : 1;
  const int steps = split*rows, stride = 2*n+1;
  // Even states are blanks. Row-wise log softmax shifts every path equally.
  std::vector<uint8_t> back(steps*stride);
  std::vector<double> dp(stride,bad);
  dp[0]=0;
  for (int t=0;t<steps;++t) {
    auto row = logits + (t/split)*(blank+1);
    for (int j=std::min(2*t+1,2*n);j>=0;--j) {
      int label = j%2 ? labels[j/2] : blank;
      int k=j;
      if (j && dp[j-1] > dp[k]) k=j-1;
      if (j>=3 && j%2 && label!=labels[j/2-1] && dp[j-2]>dp[k]) k=j-2;
      dp[j]=dp[k]+row[label];
      back[t*stride+j]=j-k;
    }
  }
  int j=dp[2*n]>dp[2*n-1] ? 2*n : 2*n-1;
  if (!std::isfinite(dp[j])) return -5;
  std::vector<int> first(n), last(n);
  for (int t=steps-1;t>=0;--t) {
    if (j%2) {
      first[j/2]=t*(8/split);
      if (!last[j/2]) last[j/2]=std::min(frames,(t+1)*(8/split));
    }
    j-=back[t*stride+j];
  }
  for(int w=0, begin=0;w<words;++w) {
    if (ends[w]<=begin || ends[w]>n) return -6;
    output[2*w]=first[begin];
    output[2*w+1]=last[ends[w]-1];
    if (output[2*w]>=output[2*w+1]) return -7;
    begin=ends[w];
  }

  // Maximize boundary confidence near CTC anchors with non-overlap and
  // six-frame minimum duration. Keep CTC spans if refinement is infeasible.
  std::vector<int> path(2*words*(frames+1));
  std::vector<double> prev(frames+1,0), cur(frames+1);
  for (int b=0;b<2*words;++b) {
    double best=bad;
    int at=0;
    for (int i=0;i<=frames;++i) {
      int k=i-(b%2 ? 6 : 0);
      if (k>=0 && prev[k]>=best) {best=prev[k]; at=k;}
      int dist=std::abs(i-output[b]);
      cur[i]=bad;
      if (dist>48 || best==bad) continue;
      double z=edges[2*std::min(i,frames-1)+b%2];
      if (!std::isfinite(z)) return -8;
      cur[i]=best+std::min(z,0.)-std::log1p(std::exp(-std::abs(z)))-0.05*dist;
      path[b*(frames+1)+i]=at;
    }
    prev.swap(cur);
  }
  int at=std::max_element(prev.begin(),prev.end())-prev.begin();
  if (prev[at]==bad) return 1;
  for (int b=2*words-1;b>=0;--b) {
    output[b]=at;
    at=path[b*(frames+1)+at];
  }
  return 0;
} catch (...) {
  return -9;
}
