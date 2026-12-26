// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The word and grapheme rules, Southeast Asian LSTM model data, and Chinese/Japanese
//! dictionary (`cjdict`) data from icu_segmenter_data 2.3.0
//! (a14f2dad852be26bad277ae704abf27a15cbfed1).
//! This provider includes the data for ICU's auto word segmenter (SEA LSTM + CJ dictionary).

#![allow(unsafe_code)] // Only the byte-for-byte upstream data macros below.

mod icu {
    pub use icu_collections as collections;
    pub use icu_segmenter as segmenter;
}

pub(crate) struct Provider;

impl Provider {
    const MUST_USE_MAKE_PROVIDER_MACRO: () = ();
}

icu_provider::marker::impl_data_provider_never_marker!(Provider);

include!("data/segmenter_break_word_v1.rs.data");
include!("data/segmenter_break_word_override_v1.rs.data");
include!("data/segmenter_break_grapheme_cluster_v1.rs.data");
include!("data/segmenter_lstm_auto_v1.rs.data");
include!("data/segmenter_dictionary_auto_v1.rs.data");

impl_segmenter_break_word_v1!(Provider);
impl_segmenter_break_word_override_v1!(Provider);
impl_segmenter_break_grapheme_cluster_v1!(Provider);
impl_segmenter_lstm_auto_v1!(Provider);
impl_segmenter_dictionary_auto_v1!(Provider);
