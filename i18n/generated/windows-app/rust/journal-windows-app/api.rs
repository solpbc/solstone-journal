// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use fluent_bundle::concurrent::FluentBundle;
use std::{collections::HashSet, sync::OnceLock};

#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub enum Value<'a> {
    String(&'a str),
    Boolean(bool),
    Integer(i64),
    Cardinal(i64),
}

#[allow(dead_code)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RenderError {
    UnknownLocale,
    UnknownMessage,
    MissingArgument(String),
    UnknownArgument(String),
    DuplicateArgument(String),
    InvalidArgumentType(String),
    OutOfRange(String),
    FormatFailed,
}

#[allow(dead_code, non_camel_case_types)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum MessageId {
    m6a6f75726e616c2e77696e646f77732e6164642e646576696365,
    m6a6f75726e616c2e77696e646f77732e61646d696e2e7465726d696e616c,
    m6a6f75726e616c2e77696e646f77732e61646f70742e6c616e64696e672e6c696e65,
    m6a6f75726e616c2e77696e646f77732e6261636b75702e6c696e65,
    m6a6f75726e616c2e77696e646f77732e6261636b75702e7469746c65,
    m6a6f75726e616c2e77696e646f77732e6272616e64,
    m6a6f75726e616c2e77696e646f77732e62726f777365722e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e62726f777365722e6c696e65,
    m6a6f75726e616c2e77696e646f77732e62726f777365722e7469746c65,
    m6a6f75726e616c2e77696e646f77732e63616e63656c,
    m6a6f75726e616c2e77696e646f77732e63686f6f73652e6c6f636174696f6e,
    m6a6f75726e616c2e77696e646f77732e636c6f7365,
    m6a6f75726e616c2e77696e646f77732e636f6e6669726d65642e6c696e65,
    m6a6f75726e616c2e77696e646f77732e636f6e74696e75652e627574746f6e,
    m6a6f75726e616c2e77696e646f77732e636f6e74696e75652e696e2e736f6c73746f6e65,
    m6a6f75726e616c2e77696e646f77732e636f70696564,
    m6a6f75726e616c2e77696e646f77732e636f706965642e61626f7574,
    m6a6f75726e616c2e77696e646f77732e636f70792e61626f7574,
    m6a6f75726e616c2e77696e646f77732e636f70792e61626f75742e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e636f70792e6c696e6b,
    m6a6f75726e616c2e77696e646f77732e636f756e74646f776e,
    m6a6f75726e616c2e77696e646f77732e646576696365732e656d7074792e626f6479,
    m6a6f75726e616c2e77696e646f77732e646576696365732e656d7074792e7469746c65,
    m6a6f75726e616c2e77696e646f77732e646576696365732e6c6f61642e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e646576696365732e6c6f6164696e67,
    m6a6f75726e616c2e77696e646f77732e646576696365732e6e6f742e72756e6e696e672e626f6479,
    m6a6f75726e616c2e77696e646f77732e646576696365732e6e6f742e72756e6e696e672e7469746c65,
    m6a6f75726e616c2e77696e646f77732e646576696365732e70656572,
    m6a6f75726e616c2e77696e646f77732e646576696365732e7469746c65,
    m6a6f75726e616c2e77696e646f77732e6469736b2e75736564,
    m6a6f75726e616c2e77696e646f77732e646973706c61792e6e6f742e72756e6e696e67,
    m6a6f75726e616c2e77696e646f77732e646973706c61792e6f746865722e6163636f756e74,
    m6a6f75726e616c2e77696e646f77732e646973706c61792e72756e6e696e67,
    m6a6f75726e616c2e77696e646f77732e646973706c61792e7374617274696e67,
    m6a6f75726e616c2e77696e646f77732e646973706c61792e73746f70706564,
    m6a6f75726e616c2e77696e646f77732e646973706c61792e73746f7070696e67,
    m6a6f75726e616c2e77696e646f77732e646f776e6c6f61642e736f6c73746f6e65,
    m6a6f75726e616c2e77696e646f77732e646f776e6c6f6164732e70726f6772657373,
    m6a6f75726e616c2e77696e646f77732e6572726f722e626f6f742e706172616d65746572,
    m6a6f75726e616c2e77696e646f77732e6572726f722e636c692e6e6f2e726561736f6e,
    m6a6f75726e616c2e77696e646f77732e6572726f722e636c692e72756e,
    m6a6f75726e616c2e77696e646f77732e6572726f722e646f776e6c6f61642e6368616e676564,
    m6a6f75726e616c2e77696e646f77732e6572726f722e666c6f772e696e74656e74,
    m6a6f75726e616c2e77696e646f77732e6572726f722e666f6c6465722e6d697373696e67,
    m6a6f75726e616c2e77696e646f77732e6572726f722e666f6c6465722e7265717569726564,
    m6a6f75726e616c2e77696e646f77732e6572726f722e68616e646f66662e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e6572726f722e69636f6e2e6279746573,
    m6a6f75726e616c2e77696e646f77732e6572726f722e69636f6e2e636f756e74,
    m6a6f75726e616c2e77696e646f77732e6572726f722e69636f6e2e656d707479,
    m6a6f75726e616c2e77696e646f77732e6572726f722e69636f6e2e6e6f2e696d616765,
    m6a6f75726e616c2e77696e646f77732e6572726f722e69636f6e2e6e6f2e73697a65,
    m6a6f75726e616c2e77696e646f77732e6572726f722e69636f6e2e706e67,
    m6a6f75726e616c2e77696e646f77732e6572726f722e69636f6e2e73697a65,
    m6a6f75726e616c2e77696e646f77732e6572726f722e6a6f75726e616c2e61646472657373,
    m6a6f75726e616c2e77696e646f77732e6572726f722e6a6f75726e616c2e6f66666c696e65,
    m6a6f75726e616c2e77696e646f77732e6572726f722e6a6f75726e616c2e726573706f6e7365,
    m6a6f75726e616c2e77696e646f77732e6572726f722e6d61726b2e6368616e676564,
    m6a6f75726e616c2e77696e646f77732e6572726f722e6f7065726174696f6e2e62757379,
    m6a6f75726e616c2e77696e646f77732e6572726f722e706167652e756e737570706f72746564,
    m6a6f75726e616c2e77696e646f77732e6572726f722e70616972696e672e6c696e6b,
    m6a6f75726e616c2e77696e646f77732e6572726f722e706172616d657465722e6d697373696e67,
    m6a6f75726e616c2e77696e646f77732e6572726f722e70726566732e756e7265616461626c65,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7265646972656374,
    m6a6f75726e616c2e77696e646f77732e6572726f722e726571756573742e756e6b6e6f776e,
    m6a6f75726e616c2e77696e646f77732e6572726f722e726f7574652e756e6b6e6f776e,
    m6a6f75726e616c2e77696e646f77732e6572726f722e72756e74696d652e6d697373696e67,
    m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e616374696f6e73,
    m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e636f6e74696e756174696f6e,
    m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e636f7079,
    m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e73657175656e6365,
    m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e7374617274,
    m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e7374617465,
    m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e756e66696e6973686564,
    m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e77616974,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7368656c6c2e6f70656e,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7369676e696e2e6f70656e,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7369676e696e2e7772697465,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7374617475732e6d697373696e67,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7374617475732e736368656d61,
    m6a6f75726e616c2e77696e646f77732e6572726f722e737465702e73617665,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7465726d696e616c2e6f70656e,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7468696e6b696e672e63686f696365,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7468696e6b696e672e756e617661696c61626c65,
    m6a6f75726e616c2e77696e646f77732e6572726f722e77696e646f772e6f70656e,
    m6a6f75726e616c2e77696e646f77732e6865616c7468,
    m6a6f75726e616c2e77696e646f77732e6865616c746879,
    m6a6f75726e616c2e77696e646f77732e686f6d652e6c696e65,
    m6a6f75726e616c2e77696e646f77732e686f6d652e7469746c65,
    m6a6f75726e616c2e77696e646f77732e6a6f75726e616c2e666f756e64,
    m6a6f75726e616c2e77696e646f77732e6c6173742e7365656e,
    m6a6f75726e616c2e77696e646f77732e6c6173742e7365656e2e6a7573742e6e6f77,
    m6a6f75726e616c2e77696e646f77732e6c6173742e7365656e2e6a7573742e6e6f772e706169726564,
    m6a6f75726e616c2e77696e646f77732e6c6173742e7365656e2e706169726564,
    m6a6f75726e616c2e77696e646f77732e6c6173742e7365656e2e756e6b6e6f776e,
    m6a6f75726e616c2e77696e646f77732e6c6173742e7365656e2e756e6b6e6f776e2e706169726564,
    m6a6f75726e616c2e77696e646f77732e6c696e6b2e657870697265642e626f6479,
    m6a6f75726e616c2e77696e646f77732e6c696e6b2e657870697265642e7469746c65,
    m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e,
    m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e6c656176652e73657475702e636f6e6669726d,
    m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e6e65772e6a6f75726e616c2e686f737465642e7368617265,
    m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e6f746865722e6a6f75726e616c73,
    m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e73616d652e6d61726b,
    m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e7368617265642e686f73746564,
    m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e73746172742e6e65772e6a6f75726e616c,
    m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e73746172742e6e65772e6a6f75726e616c2e636f6e6669726d,
    m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e73746172742e6e65772e6a6f75726e616c2e636f6e6669726d2e7469746c65,
    m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e73746172742e6e65772e6a6f75726e616c2e68656c70,
    m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e7377697463682e627574746f6e,
    m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e7377697463682e636f6e6669726d,
    m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e7377697463682e636f6e6669726d2e7469746c65,
    m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e7377697463682e746f2e6a6f75726e616c,
    m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e7469746c65,
    m6a6f75726e616c2e77696e646f77732e6c6f636b2e616374696f6e,
    m6a6f75726e616c2e77696e646f77732e6c6f636b2e626f6479,
    m6a6f75726e616c2e77696e646f77732e6c6f636b2e636c656172,
    m6a6f75726e616c2e77696e646f77732e6c6f636b2e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e6c6f636b2e6f6666,
    m6a6f75726e616c2e77696e646f77732e6c6f636b2e7469746c65,
    m6a6f75726e616c2e77696e646f77732e6d61726b2e656d7074792e6e616d65,
    m6a6f75726e616c2e77696e646f77732e6d61726b2e6e616d65,
    m6a6f75726e616c2e77696e646f77732e6d61726b2e706c616365686f6c6465722e776f726473,
    m6a6f75726e616c2e77696e646f77732e6d61726b2e756e617661696c61626c652e6e616d65,
    m6a6f75726e616c2e77696e646f77732e6d61726b2e756e617661696c61626c652e776f726473,
    m6a6f75726e616c2e77696e646f77732e6d6f64656c732e646f776e6c6f6164696e67,
    m6a6f75726e616c2e77696e646f77732e6d6f64656c732e6d697373696e67,
    m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e636c6f73652e636f6e6669726d,
    m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e636c6f73652e637461,
    m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e636c6f736564,
    m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e636c6f7365642e68656c70,
    m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e636c6f7365642e68656c702e77696e646f7773,
    m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6e6f742e726561636861626c65,
    m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6f70656e,
    m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6f70656e2e6167656e7473,
    m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6f70656e2e6167656e74732e77696e646f7773,
    m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6f70656e2e637461,
    m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6f70656e2e646972656374,
    m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6f70656e2e6469726563742e77696e646f7773,
    m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6f70656e2e756e74696c,
    m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6f70656e2e756e74696c2e77696e646f7773,
    m6a6f75726e616c2e77696e646f77732e6e657665722e636f6e6e6563746564,
    m6a6f75726e616c2e77696e646f77732e6e657665722e636f6e6e65637465642e706169726564,
    m6a6f75726e616c2e77696e646f77732e6f70656e2e6261636b7570,
    m6a6f75726e616c2e77696e646f77732e6f70656e2e62726f77736572,
    m6a6f75726e616c2e77696e646f77732e6f70656e2e66726573682e6c696e6b,
    m6a6f75726e616c2e77696e646f77732e6f70656e2e6a6f75726e616c,
    m6a6f75726e616c2e77696e646f77732e6f746865722e6163636f756e742e626f6479,
    m6a6f75726e616c2e77696e646f77732e6f746865722e6163636f756e742e7469746c65,
    m6a6f75726e616c2e77696e646f77732e706169722e746869732e7063,
    m6a6f75726e616c2e77696e646f77732e7061697265642e646f6e65,
    m6a6f75726e616c2e77696e646f77732e7061697265642e68656164696e67,
    m6a6f75726e616c2e77696e646f77732e7061697265642e68656164696e672e756e6e616d6564,
    m6a6f75726e616c2e77696e646f77732e7061697265642e6e6f7465,
    m6a6f75726e616c2e77696e646f77732e7061697265642e6e6f74652e616e797768657265,
    m6a6f75726e616c2e77696e646f77732e7061697265642e6e6f74652e746869732e7063,
    m6a6f75726e616c2e77696e646f77732e7061697265642e72656d6f76652e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e7061697265642e72656d6f766564,
    m6a6f75726e616c2e77696e646f77732e7061697265642e756e70616972,
    m6a6f75726e616c2e77696e646f77732e70616972696e672e636c6f736564,
    m6a6f75726e616c2e77696e646f77732e70616972696e672e636f6465,
    m6a6f75726e616c2e77696e646f77732e70616972696e672e6661696c65642e7469746c65,
    m6a6f75726e616c2e77696e646f77732e70616972696e672e696e737472756374696f6e73,
    m6a6f75726e616c2e77696e646f77732e70616972696e672e6f70656e696e67,
    m6a6f75726e616c2e77696e646f77732e70616972696e672e746869732e7063,
    m6a6f75726e616c2e77696e646f77732e70616972696e672e746869732e70632e636f7079,
    m6a6f75726e616c2e77696e646f77732e70616e65732e6261636b7570,
    m6a6f75726e616c2e77696e646f77732e70616e65732e64657669636573,
    m6a6f75726e616c2e77696e646f77732e70616e65732e686f6d65,
    m6a6f75726e616c2e77696e646f77732e70616e65732e6a6f75726e616c,
    m6a6f75726e616c2e77696e646f77732e70616e65732e72756e,
    m6a6f75726e616c2e77696e646f77732e70616e65732e73746172747570,
    m6a6f75726e616c2e77696e646f77732e70616e65732e75706461746573,
    m6a6f75726e616c2e77696e646f77732e706565722e6a6f75726e616c73,
    m6a6f75726e616c2e77696e646f77732e71756974,
    m6a6f75726e616c2e77696e646f77732e7175697474696e67,
    m6a6f75726e616c2e77696e646f77732e72656c61792e7365747570,
    m6a6f75726e616c2e77696e646f77732e72656d6f7665,
    m6a6f75726e616c2e77696e646f77732e72656d6f76652e626f6479,
    m6a6f75726e616c2e77696e646f77732e72656d6f76652e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e72656d6f76652e7469746c65,
    m6a6f75726e616c2e77696e646f77732e72657374617274,
    m6a6f75726e616c2e77696e646f77732e72756e2e73746174652e6c696e6b,
    m6a6f75726e616c2e77696e646f77732e73657475702e6170702e7465726d,
    m6a6f75726e616c2e77696e646f77732e73657475702e6170702e74657874,
    m6a6f75726e616c2e77696e646f77732e73657475702e62616e64,
    m6a6f75726e616c2e77696e646f77732e73657475702e666974732e7469746c65,
    m6a6f75726e616c2e77696e646f77732e73657475702e666f6c6465722e6c6162656c,
    m6a6f75726e616c2e77696e646f77732e73657475702e666f6c6465722e6f7665726c617073,
    m6a6f75726e616c2e77696e646f77732e73657475702e666f6c6465722e74657874,
    m6a6f75726e616c2e77696e646f77732e73657475702e666f6c6465722e7469746c65,
    m6a6f75726e616c2e77696e646f77732e73657475702e676f2e6261636b2e746f2e6a6f75726e616c,
    m6a6f75726e616c2e77696e646f77732e73657475702e6a6f75726e616c2e7465726d,
    m6a6f75726e616c2e77696e646f77732e73657475702e6a6f75726e616c2e74657874,
    m6a6f75726e616c2e77696e646f77732e73657475702e6c6f63616c2e64657363,
    m6a6f75726e616c2e77696e646f77732e73657475702e6f6e2e746869732e7063,
    m6a6f75726e616c2e77696e646f77732e73657475702e726573746f72652e66726f6d2e6261636b7570,
    m6a6f75726e616c2e77696e646f77732e73657475702e7369676e2e696e,
    m6a6f75726e616c2e77696e646f77732e73657475702e7374617274,
    m6a6f75726e616c2e77696e646f77732e73657475702e73746570,
    m6a6f75726e616c2e77696e646f77732e73657475702e73746f70706564,
    m6a6f75726e616c2e77696e646f77732e73657475702e7375627469746c65,
    m6a6f75726e616c2e77696e646f77732e73657475702e7468696e6b696e672e6c656164,
    m6a6f75726e616c2e77696e646f77732e73657475702e7468696e6b696e672e7465726d,
    m6a6f75726e616c2e77696e646f77732e73657475702e7468696e6b696e672e74657874,
    m6a6f75726e616c2e77696e646f77732e73657475702e7468696e6b696e672e7469746c65,
    m6a6f75726e616c2e77696e646f77732e73657475702e7469746c65,
    m6a6f75726e616c2e77696e646f77732e73686f772e696e2e6578706c6f726572,
    m6a6f75726e616c2e77696e646f77732e7369676e696e2e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e73697a652e6279746573,
    m6a6f75726e616c2e77696e646f77732e73697a652e6762,
    m6a6f75726e616c2e77696e646f77732e73697a652e6b62,
    m6a6f75726e616c2e77696e646f77732e73697a652e6d62,
    m6a6f75726e616c2e77696e646f77732e73697a652e7462,
    m6a6f75726e616c2e77696e646f77732e7374617274,
    m6a6f75726e616c2e77696e646f77732e73746172742e61742e7369676e2e696e,
    m6a6f75726e616c2e77696e646f77732e737461727475702e7469746c65,
    m6a6f75726e616c2e77696e646f77732e7374617475732e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e73746570732e627261696e,
    m6a6f75726e616c2e77696e646f77732e73746570732e646f63746f72,
    m6a6f75726e616c2e77696e646f77732e73746570732e696e7374616c6c2e6d6f64656c73,
    m6a6f75726e616c2e77696e646f77732e73746570732e6a6f75726e616c,
    m6a6f75726e616c2e77696e646f77732e73746570732e73657276696365,
    m6a6f75726e616c2e77696e646f77732e73746f70,
    m6a6f75726e616c2e77696e646f77732e7469746c65,
    m6a6f75726e616c2e77696e646f77732e7472792e616761696e,
    m6a6f75726e616c2e77696e646f77732e756e6b6e6f776e,
    m6a6f75726e616c2e77696e646f77732e756e6e616d65642e646576696365,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6175746f2e636865636b,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6175746f2e646f776e6c6f6164,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6175746f6d61746963,
    m6a6f75726e616c2e77696e646f77732e757064617465732e617661696c61626c652e7375627469746c65,
    m6a6f75726e616c2e77696e646f77732e757064617465732e617661696c61626c652e7469746c65,
    m6a6f75726e616c2e77696e646f77732e757064617465732e636865636b2e616761696e,
    m6a6f75726e616c2e77696e646f77732e757064617465732e636865636b2e6e6f77,
    m6a6f75726e616c2e77696e646f77732e757064617465732e636865636b696e67,
    m6a6f75726e616c2e77696e646f77732e757064617465732e636865636b696e672e776974682e646f776e6c6f61646564,
    m6a6f75726e616c2e77696e646f77732e757064617465732e646179,
    m6a6f75726e616c2e77696e646f77732e757064617465732e646566657272616c2e6d657465726564,
    m6a6f75726e616c2e77696e646f77732e757064617465732e646566657272616c2e72657374726963746564,
    m6a6f75726e616c2e77696e646f77732e757064617465732e646566657272616c2e726f616d696e67,
    m6a6f75726e616c2e77696e646f77732e757064617465732e646566657272616c2e756e6b6e6f776e,
    m6a6f75726e616c2e77696e646f77732e757064617465732e646f776e6c6f6164,
    m6a6f75726e616c2e77696e646f77732e757064617465732e646f776e6c6f6164696e672e72657461696e732e646f776e6c6f61646564,
    m6a6f75726e616c2e77696e646f77732e757064617465732e646f776e6c6f6164696e672e7469746c65,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e636865636b2e626f6479,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e636865636b2e72657461696e65642e626f6479,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e636865636b2e7469746c65,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e646f776e6c6f61642e626f6479,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e646f776e6c6f61642e72657461696e65642e626f6479,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e646f776e6c6f61642e7469746c65,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e696e7374616c6c2e626f6479,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e696e7374616c6c2e6d697373696e67,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e696e7374616c6c2e7469746c65,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e73746f702e626f6479,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e73746f702e7469746c65,
    m6a6f75726e616c2e77696e646f77732e757064617465732e686561646572,
    m6a6f75726e616c2e77696e646f77732e757064617465732e686f772e6f6674656e,
    m6a6f75726e616c2e77696e646f77732e757064617465732e696e7374616c6c,
    m6a6f75726e616c2e77696e646f77732e757064617465732e696e7374616c6c696e672e7375627469746c65,
    m6a6f75726e616c2e77696e646f77732e757064617465732e696e7374616c6c696e672e7469746c65,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6a7573742e6e6f77,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6c6173742e636865636b6564,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6d6f6e7468,
    m6a6f75726e616c2e77696e646f77732e757064617465732e6e657665722e636865636b6564,
    m6a6f75726e616c2e77696e646f77732e757064617465732e70726976616379,
    m6a6f75726e616c2e77696e646f77732e757064617465732e72656164792e7469746c65,
    m6a6f75726e616c2e77696e646f77732e757064617465732e72657472792e636865636b,
    m6a6f75726e616c2e77696e646f77732e757064617465732e72657472792e646f776e6c6f6164,
    m6a6f75726e616c2e77696e646f77732e757064617465732e756e617661696c61626c652e7375627469746c65,
    m6a6f75726e616c2e77696e646f77732e757064617465732e756e617661696c61626c652e7469746c65,
    m6a6f75726e616c2e77696e646f77732e757064617465732e75702e746f2e64617465,
    m6a6f75726e616c2e77696e646f77732e757064617465732e7765656b,
    m6a6f75726e616c2e77696e646f77732e776861742e68617070656e6564,
    m6a6f75726e616c2e77696e646f77732e796f75722e64657669636573,
}

static FTL_0: &[u8] = include_bytes!("en-US.ftl.lz4");
static FTL_1: &[u8] = include_bytes!("es-419.ftl.lz4");
static FTL_2: &[u8] = include_bytes!("de.ftl.lz4");
static FTL_3: &[u8] = include_bytes!("it.ftl.lz4");
static FTL_4: &[u8] = include_bytes!("te.ftl.lz4");
static FTL_5: &[u8] = include_bytes!("th.ftl.lz4");
static FTL_6: &[u8] = include_bytes!("my.ftl.lz4");
static FTL_7: &[u8] = include_bytes!("hi.ftl.lz4");
static FTL_8: &[u8] = include_bytes!("zh-Hans.ftl.lz4");
static FTL_9: &[u8] = include_bytes!("fr.ftl.lz4");

#[allow(dead_code, unused_parens)]
fn plural_category(family: Option<&str>, count: i64) -> &'static str {
    let n = count.unsigned_abs();
    let _ = n;
    match family {
        Some("en") => if n == 1 { "one" } else { "other" },
        Some("one-many") => if n == 1 { "one" } else if n != 0 && n % 1000000 == 0 { "many" } else { "other" },
        Some("other") => "other",
        Some("one-zero") => if n == 0 || n == 1 { "one" } else { "other" },
        Some("one-zero-many") => if n == 0 || n == 1 { "one" } else if n != 0 && n % 1000000 == 0 { "many" } else { "other" },
        _ => "other",
    }
}

#[allow(dead_code)]
pub fn render_dotted(locale: &str, dotted_id: &str, args: &[(&str, Value)]) -> Result<String, RenderError> { render_dotted_with_options(locale, dotted_id, args, true) }

#[allow(dead_code)]
pub fn render_dotted_with_options(locale: &str, dotted_id: &str, args: &[(&str, Value)], use_isolating: bool) -> Result<String, RenderError> {
    static IDS: &[(&str, usize)] = &[
        ("journal.windows.add.device", 0),
        ("journal.windows.admin.terminal", 1),
        ("journal.windows.adopt.landing.line", 2),
        ("journal.windows.backup.line", 3),
        ("journal.windows.backup.title", 4),
        ("journal.windows.brand", 5),
        ("journal.windows.browser.failed", 6),
        ("journal.windows.browser.line", 7),
        ("journal.windows.browser.title", 8),
        ("journal.windows.cancel", 9),
        ("journal.windows.choose.location", 10),
        ("journal.windows.close", 11),
        ("journal.windows.confirmed.line", 12),
        ("journal.windows.continue.button", 13),
        ("journal.windows.continue.in.solstone", 14),
        ("journal.windows.copied", 15),
        ("journal.windows.copied.about", 16),
        ("journal.windows.copy.about", 17),
        ("journal.windows.copy.about.failed", 18),
        ("journal.windows.copy.link", 19),
        ("journal.windows.countdown", 20),
        ("journal.windows.devices.empty.body", 21),
        ("journal.windows.devices.empty.title", 22),
        ("journal.windows.devices.load.failed", 23),
        ("journal.windows.devices.loading", 24),
        ("journal.windows.devices.not.running.body", 25),
        ("journal.windows.devices.not.running.title", 26),
        ("journal.windows.devices.peer", 27),
        ("journal.windows.devices.title", 28),
        ("journal.windows.disk.used", 29),
        ("journal.windows.display.not.running", 30),
        ("journal.windows.display.other.account", 31),
        ("journal.windows.display.running", 32),
        ("journal.windows.display.starting", 33),
        ("journal.windows.display.stopped", 34),
        ("journal.windows.display.stopping", 35),
        ("journal.windows.download.solstone", 36),
        ("journal.windows.downloads.progress", 37),
        ("journal.windows.error.boot.parameter", 38),
        ("journal.windows.error.cli.no.reason", 39),
        ("journal.windows.error.cli.run", 40),
        ("journal.windows.error.download.changed", 41),
        ("journal.windows.error.flow.intent", 42),
        ("journal.windows.error.folder.missing", 43),
        ("journal.windows.error.folder.required", 44),
        ("journal.windows.error.handoff.failed", 45),
        ("journal.windows.error.icon.bytes", 46),
        ("journal.windows.error.icon.count", 47),
        ("journal.windows.error.icon.empty", 48),
        ("journal.windows.error.icon.no.image", 49),
        ("journal.windows.error.icon.no.size", 50),
        ("journal.windows.error.icon.png", 51),
        ("journal.windows.error.icon.size", 52),
        ("journal.windows.error.journal.address", 53),
        ("journal.windows.error.journal.offline", 54),
        ("journal.windows.error.journal.response", 55),
        ("journal.windows.error.mark.changed", 56),
        ("journal.windows.error.operation.busy", 57),
        ("journal.windows.error.page.unsupported", 58),
        ("journal.windows.error.pairing.link", 59),
        ("journal.windows.error.parameter.missing", 60),
        ("journal.windows.error.prefs.unreadable", 61),
        ("journal.windows.error.redirect", 62),
        ("journal.windows.error.request.unknown", 63),
        ("journal.windows.error.route.unknown", 64),
        ("journal.windows.error.runtime.missing", 65),
        ("journal.windows.error.setup.actions", 66),
        ("journal.windows.error.setup.continuation", 67),
        ("journal.windows.error.setup.copy", 68),
        ("journal.windows.error.setup.sequence", 69),
        ("journal.windows.error.setup.start", 70),
        ("journal.windows.error.setup.state", 71),
        ("journal.windows.error.setup.unfinished", 72),
        ("journal.windows.error.setup.wait", 73),
        ("journal.windows.error.shell.open", 74),
        ("journal.windows.error.signin.open", 75),
        ("journal.windows.error.signin.write", 76),
        ("journal.windows.error.status.missing", 77),
        ("journal.windows.error.status.schema", 78),
        ("journal.windows.error.step.save", 79),
        ("journal.windows.error.terminal.open", 80),
        ("journal.windows.error.thinking.choice", 81),
        ("journal.windows.error.thinking.unavailable", 82),
        ("journal.windows.error.window.open", 83),
        ("journal.windows.health", 84),
        ("journal.windows.healthy", 85),
        ("journal.windows.home.line", 86),
        ("journal.windows.home.title", 87),
        ("journal.windows.journal.found", 88),
        ("journal.windows.last.seen", 89),
        ("journal.windows.last.seen.just.now", 90),
        ("journal.windows.last.seen.just.now.paired", 91),
        ("journal.windows.last.seen.paired", 92),
        ("journal.windows.last.seen.unknown", 93),
        ("journal.windows.last.seen.unknown.paired", 94),
        ("journal.windows.link.expired.body", 95),
        ("journal.windows.link.expired.title", 96),
        ("journal.windows.location", 97),
        ("journal.windows.location.leave.setup.confirm", 98),
        ("journal.windows.location.new.journal.hosted.share", 99),
        ("journal.windows.location.other.journals", 100),
        ("journal.windows.location.same.mark", 101),
        ("journal.windows.location.shared.hosted", 102),
        ("journal.windows.location.start.new.journal", 103),
        ("journal.windows.location.start.new.journal.confirm", 104),
        ("journal.windows.location.start.new.journal.confirm.title", 105),
        ("journal.windows.location.start.new.journal.help", 106),
        ("journal.windows.location.switch.button", 107),
        ("journal.windows.location.switch.confirm", 108),
        ("journal.windows.location.switch.confirm.title", 109),
        ("journal.windows.location.switch.to.journal", 110),
        ("journal.windows.location.title", 111),
        ("journal.windows.lock.action", 112),
        ("journal.windows.lock.body", 113),
        ("journal.windows.lock.clear", 114),
        ("journal.windows.lock.failed", 115),
        ("journal.windows.lock.off", 116),
        ("journal.windows.lock.title", 117),
        ("journal.windows.mark.empty.name", 118),
        ("journal.windows.mark.name", 119),
        ("journal.windows.mark.placeholder.words", 120),
        ("journal.windows.mark.unavailable.name", 121),
        ("journal.windows.mark.unavailable.words", 122),
        ("journal.windows.models.downloading", 123),
        ("journal.windows.models.missing", 124),
        ("journal.windows.network.close.confirm", 125),
        ("journal.windows.network.close.cta", 126),
        ("journal.windows.network.closed", 127),
        ("journal.windows.network.closed.help", 128),
        ("journal.windows.network.closed.help.windows", 129),
        ("journal.windows.network.failed", 130),
        ("journal.windows.network.not.reachable", 131),
        ("journal.windows.network.open", 132),
        ("journal.windows.network.open.agents", 133),
        ("journal.windows.network.open.agents.windows", 134),
        ("journal.windows.network.open.cta", 135),
        ("journal.windows.network.open.direct", 136),
        ("journal.windows.network.open.direct.windows", 137),
        ("journal.windows.network.open.until", 138),
        ("journal.windows.network.open.until.windows", 139),
        ("journal.windows.never.connected", 140),
        ("journal.windows.never.connected.paired", 141),
        ("journal.windows.open.backup", 142),
        ("journal.windows.open.browser", 143),
        ("journal.windows.open.fresh.link", 144),
        ("journal.windows.open.journal", 145),
        ("journal.windows.other.account.body", 146),
        ("journal.windows.other.account.title", 147),
        ("journal.windows.pair.this.pc", 148),
        ("journal.windows.paired.done", 149),
        ("journal.windows.paired.heading", 150),
        ("journal.windows.paired.heading.unnamed", 151),
        ("journal.windows.paired.note", 152),
        ("journal.windows.paired.note.anywhere", 153),
        ("journal.windows.paired.note.this.pc", 154),
        ("journal.windows.paired.remove.failed", 155),
        ("journal.windows.paired.removed", 156),
        ("journal.windows.paired.unpair", 157),
        ("journal.windows.pairing.closed", 158),
        ("journal.windows.pairing.code", 159),
        ("journal.windows.pairing.failed.title", 160),
        ("journal.windows.pairing.instructions", 161),
        ("journal.windows.pairing.opening", 162),
        ("journal.windows.pairing.this.pc", 163),
        ("journal.windows.pairing.this.pc.copy", 164),
        ("journal.windows.panes.backup", 165),
        ("journal.windows.panes.devices", 166),
        ("journal.windows.panes.home", 167),
        ("journal.windows.panes.journal", 168),
        ("journal.windows.panes.run", 169),
        ("journal.windows.panes.startup", 170),
        ("journal.windows.panes.updates", 171),
        ("journal.windows.peer.journals", 172),
        ("journal.windows.quit", 173),
        ("journal.windows.quitting", 174),
        ("journal.windows.relay.setup", 175),
        ("journal.windows.remove", 176),
        ("journal.windows.remove.body", 177),
        ("journal.windows.remove.failed", 178),
        ("journal.windows.remove.title", 179),
        ("journal.windows.restart", 180),
        ("journal.windows.run.state.link", 181),
        ("journal.windows.setup.app.term", 182),
        ("journal.windows.setup.app.text", 183),
        ("journal.windows.setup.band", 184),
        ("journal.windows.setup.fits.title", 185),
        ("journal.windows.setup.folder.label", 186),
        ("journal.windows.setup.folder.overlaps", 187),
        ("journal.windows.setup.folder.text", 188),
        ("journal.windows.setup.folder.title", 189),
        ("journal.windows.setup.go.back.to.journal", 190),
        ("journal.windows.setup.journal.term", 191),
        ("journal.windows.setup.journal.text", 192),
        ("journal.windows.setup.local.desc", 193),
        ("journal.windows.setup.on.this.pc", 194),
        ("journal.windows.setup.restore.from.backup", 195),
        ("journal.windows.setup.sign.in", 196),
        ("journal.windows.setup.start", 197),
        ("journal.windows.setup.step", 198),
        ("journal.windows.setup.stopped", 199),
        ("journal.windows.setup.subtitle", 200),
        ("journal.windows.setup.thinking.lead", 201),
        ("journal.windows.setup.thinking.term", 202),
        ("journal.windows.setup.thinking.text", 203),
        ("journal.windows.setup.thinking.title", 204),
        ("journal.windows.setup.title", 205),
        ("journal.windows.show.in.explorer", 206),
        ("journal.windows.signin.failed", 207),
        ("journal.windows.size.bytes", 208),
        ("journal.windows.size.gb", 209),
        ("journal.windows.size.kb", 210),
        ("journal.windows.size.mb", 211),
        ("journal.windows.size.tb", 212),
        ("journal.windows.start", 213),
        ("journal.windows.start.at.sign.in", 214),
        ("journal.windows.startup.title", 215),
        ("journal.windows.status.failed", 216),
        ("journal.windows.steps.brain", 217),
        ("journal.windows.steps.doctor", 218),
        ("journal.windows.steps.install.models", 219),
        ("journal.windows.steps.journal", 220),
        ("journal.windows.steps.service", 221),
        ("journal.windows.stop", 222),
        ("journal.windows.title", 223),
        ("journal.windows.try.again", 224),
        ("journal.windows.unknown", 225),
        ("journal.windows.unnamed.device", 226),
        ("journal.windows.updates.auto.check", 227),
        ("journal.windows.updates.auto.download", 228),
        ("journal.windows.updates.automatic", 229),
        ("journal.windows.updates.available.subtitle", 230),
        ("journal.windows.updates.available.title", 231),
        ("journal.windows.updates.check.again", 232),
        ("journal.windows.updates.check.now", 233),
        ("journal.windows.updates.checking", 234),
        ("journal.windows.updates.checking.with.downloaded", 235),
        ("journal.windows.updates.day", 236),
        ("journal.windows.updates.deferral.metered", 237),
        ("journal.windows.updates.deferral.restricted", 238),
        ("journal.windows.updates.deferral.roaming", 239),
        ("journal.windows.updates.deferral.unknown", 240),
        ("journal.windows.updates.download", 241),
        ("journal.windows.updates.downloading.retains.downloaded", 242),
        ("journal.windows.updates.downloading.title", 243),
        ("journal.windows.updates.failure.check.body", 244),
        ("journal.windows.updates.failure.check.retained.body", 245),
        ("journal.windows.updates.failure.check.title", 246),
        ("journal.windows.updates.failure.download.body", 247),
        ("journal.windows.updates.failure.download.retained.body", 248),
        ("journal.windows.updates.failure.download.title", 249),
        ("journal.windows.updates.failure.install.body", 250),
        ("journal.windows.updates.failure.install.missing", 251),
        ("journal.windows.updates.failure.install.title", 252),
        ("journal.windows.updates.failure.stop.body", 253),
        ("journal.windows.updates.failure.stop.title", 254),
        ("journal.windows.updates.header", 255),
        ("journal.windows.updates.how.often", 256),
        ("journal.windows.updates.install", 257),
        ("journal.windows.updates.installing.subtitle", 258),
        ("journal.windows.updates.installing.title", 259),
        ("journal.windows.updates.just.now", 260),
        ("journal.windows.updates.last.checked", 261),
        ("journal.windows.updates.month", 262),
        ("journal.windows.updates.never.checked", 263),
        ("journal.windows.updates.privacy", 264),
        ("journal.windows.updates.ready.title", 265),
        ("journal.windows.updates.retry.check", 266),
        ("journal.windows.updates.retry.download", 267),
        ("journal.windows.updates.unavailable.subtitle", 268),
        ("journal.windows.updates.unavailable.title", 269),
        ("journal.windows.updates.up.to.date", 270),
        ("journal.windows.updates.week", 271),
        ("journal.windows.what.happened", 272),
        ("journal.windows.your.devices", 273),
    ];
    let pos = IDS.binary_search_by_key(&dotted_id, |(name, _)| *name).map_err(|_| RenderError::UnknownMessage)?;
    render_index(locale, IDS[pos].1, args, use_isolating)
}

#[allow(dead_code)]
pub fn render(locale: &str, id: MessageId, args: &[(&str, Value)]) -> Result<String, RenderError> { render_with_options(locale, id, args, true) }

#[allow(dead_code)]
pub fn render_with_options(locale: &str, id: MessageId, args: &[(&str, Value)], use_isolating: bool) -> Result<String, RenderError> {
    render_index(locale, id as usize, args, use_isolating)
}

fn render_index(locale: &str, index: usize, args: &[(&str, Value)], use_isolating: bool) -> Result<String, RenderError> {
    let mut seen = HashSet::new();
    for (name, _) in args {
        if !seen.insert(*name) {
            return Err(RenderError::DuplicateArgument((*name).to_string()));
        }
    }

    let (bundle, cardinal_rule) = match (locale, use_isolating) {
        ("en-US", false) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_0, false)), Some("en"))
        }
        ("en-US", true) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_0, true)), Some("en"))
        }
        ("es-419", false) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_1, false)), Some("one-many"))
        }
        ("es-419", true) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_1, true)), Some("one-many"))
        }
        ("de", false) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_2, false)), Some("en"))
        }
        ("de", true) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_2, true)), Some("en"))
        }
        ("it", false) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_3, false)), Some("one-many"))
        }
        ("it", true) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_3, true)), Some("one-many"))
        }
        ("te", false) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_4, false)), Some("en"))
        }
        ("te", true) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_4, true)), Some("en"))
        }
        ("th", false) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_5, false)), Some("other"))
        }
        ("th", true) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_5, true)), Some("other"))
        }
        ("my", false) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_6, false)), Some("other"))
        }
        ("my", true) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_6, true)), Some("other"))
        }
        ("hi", false) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_7, false)), Some("one-zero"))
        }
        ("hi", true) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_7, true)), Some("one-zero"))
        }
        ("zh-Hans", false) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_8, false)), Some("other"))
        }
        ("zh-Hans", true) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_8, true)), Some("other"))
        }
        ("fr", false) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_9, false)), Some("one-zero-many"))
        }
        ("fr", true) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_9, true)), Some("one-zero-many"))
        }
        _ => return Err(RenderError::UnknownLocale),
    };

    let (res_key, fluent_args) = prepare_message(&MESSAGES[index], args, cardinal_rule)?;
    let bundle = bundle.as_ref().map_err(Clone::clone)?;
    let msg = bundle.get_message(res_key).ok_or(RenderError::FormatFailed)?;
    let pattern = msg.value().ok_or(RenderError::FormatFailed)?;
    let mut errs = vec![];
    let formatted = bundle.format_pattern(pattern, Some(&fluent_args), &mut errs);
    if !errs.is_empty() {
        return Err(RenderError::FormatFailed);
    }
    Ok(formatted.into_owned())
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
enum ArgType {
    String,
    Boolean,
    Integer,
    Cardinal,
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
struct ArgDesc {
    name: &'static str,
    kind: ArgType,
    min: i64,
    max: i64,
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
enum Intent {
    Text,
    Enum {
        selector_idx: usize,
        variants: &'static [(&'static str, &'static str)],
        default_key: &'static str,
    },
    Cardinal {
        selector_idx: usize,
        inline_selectors: &'static [(&'static str, usize)],
    },
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
struct MessageDesc {
    key: &'static str,
    args: &'static [ArgDesc],
    intent: Intent,
}

#[allow(dead_code)]
const fn text_msg(key: &'static str, args: &'static [ArgDesc]) -> MessageDesc {
    MessageDesc { key, args, intent: Intent::Text }
}

#[allow(dead_code)]
const fn arg_s(name: &'static str) -> ArgDesc {
    ArgDesc { name, kind: ArgType::String, min: 0, max: 0 }
}

#[allow(dead_code)]
const fn arg_b(name: &'static str) -> ArgDesc {
    ArgDesc { name, kind: ArgType::Boolean, min: 0, max: 0 }
}

#[allow(dead_code)]
const fn arg_i(name: &'static str, min: i64, max: i64) -> ArgDesc {
    ArgDesc { name, kind: ArgType::Integer, min, max }
}

#[allow(dead_code)]
const fn arg_c(name: &'static str, min: i64, max: i64) -> ArgDesc {
    ArgDesc { name, kind: ArgType::Cardinal, min, max }
}

static MESSAGES: &[MessageDesc] = &[
    text_msg("m6a6f75726e616c2e77696e646f77732e6164642e646576696365", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e61646d696e2e7465726d696e616c", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e61646f70742e6c616e64696e672e6c696e65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6261636b75702e6c696e65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6261636b75702e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6272616e64", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e62726f777365722e6661696c6564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e62726f777365722e6c696e65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e62726f777365722e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e63616e63656c", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e63686f6f73652e6c6f636174696f6e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e636c6f7365", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e636f6e6669726d65642e6c696e65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e636f6e74696e75652e627574746f6e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e636f6e74696e75652e696e2e736f6c73746f6e65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e636f70696564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e636f706965642e61626f7574", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e636f70792e61626f7574", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e636f70792e61626f75742e6661696c6564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e636f70792e6c696e6b", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e636f756e74646f776e", &[arg_s("time")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e646576696365732e656d7074792e626f6479", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e646576696365732e656d7074792e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e646576696365732e6c6f61642e6661696c6564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e646576696365732e6c6f6164696e67", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e646576696365732e6e6f742e72756e6e696e672e626f6479", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e646576696365732e6e6f742e72756e6e696e672e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e646576696365732e70656572", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e646576696365732e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6469736b2e75736564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e646973706c61792e6e6f742e72756e6e696e67", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e646973706c61792e6f746865722e6163636f756e74", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e646973706c61792e72756e6e696e67", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e646973706c61792e7374617274696e67", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e646973706c61792e73746f70706564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e646973706c61792e73746f7070696e67", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e646f776e6c6f61642e736f6c73746f6e65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e646f776e6c6f6164732e70726f6772657373", &[arg_s("done"), arg_s("total")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e626f6f742e706172616d65746572", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e636c692e6e6f2e726561736f6e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e636c692e72756e", &[arg_s("error")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e646f776e6c6f61642e6368616e676564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e666c6f772e696e74656e74", &[arg_s("intent")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e666f6c6465722e6d697373696e67", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e666f6c6465722e7265717569726564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e68616e646f66662e6661696c6564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e69636f6e2e6279746573", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e69636f6e2e636f756e74", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e69636f6e2e656d707479", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e69636f6e2e6e6f2e696d616765", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e69636f6e2e6e6f2e73697a65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e69636f6e2e706e67", &[arg_s("side")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e69636f6e2e73697a65", &[arg_s("side")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e6a6f75726e616c2e61646472657373", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e6a6f75726e616c2e6f66666c696e65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e6a6f75726e616c2e726573706f6e7365", &[arg_s("status")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e6d61726b2e6368616e676564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e6f7065726174696f6e2e62757379", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e706167652e756e737570706f72746564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e70616972696e672e6c696e6b", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e706172616d657465722e6d697373696e67", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e70726566732e756e7265616461626c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e7265646972656374", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e726571756573742e756e6b6e6f776e", &[arg_s("command")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e726f7574652e756e6b6e6f776e", &[arg_s("method"), arg_s("path")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e72756e74696d652e6d697373696e67", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e616374696f6e73", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e636f6e74696e756174696f6e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e636f7079", &[arg_s("error")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e73657175656e6365", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e7374617274", &[arg_s("error")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e7374617465", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e756e66696e6973686564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e77616974", &[arg_s("error")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e7368656c6c2e6f70656e", &[arg_s("target")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e7369676e696e2e6f70656e", &[arg_s("opened")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e7369676e696e2e7772697465", &[arg_s("result")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e7374617475732e6d697373696e67", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e7374617475732e736368656d61", &[arg_s("schema")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e737465702e73617665", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e7465726d696e616c2e6f70656e", &[arg_s("error")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e7468696e6b696e672e63686f696365", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e7468696e6b696e672e756e617661696c61626c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6572726f722e77696e646f772e6f70656e", &[arg_s("reason")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6865616c7468", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6865616c746879", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e686f6d652e6c696e65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e686f6d652e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6a6f75726e616c2e666f756e64", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6173742e7365656e", &[arg_s("relative")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6173742e7365656e2e6a7573742e6e6f77", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6173742e7365656e2e6a7573742e6e6f772e706169726564", &[arg_s("date")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6173742e7365656e2e706169726564", &[arg_s("relative"), arg_s("date")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6173742e7365656e2e756e6b6e6f776e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6173742e7365656e2e756e6b6e6f776e2e706169726564", &[arg_s("date")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c696e6b2e657870697265642e626f6479", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c696e6b2e657870697265642e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e6c656176652e73657475702e636f6e6669726d", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e6e65772e6a6f75726e616c2e686f737465642e7368617265", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e6f746865722e6a6f75726e616c73", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e73616d652e6d61726b", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e7368617265642e686f73746564", &[arg_s("path")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e73746172742e6e65772e6a6f75726e616c", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e73746172742e6e65772e6a6f75726e616c2e636f6e6669726d", &[arg_s("path")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e73746172742e6e65772e6a6f75726e616c2e636f6e6669726d2e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e73746172742e6e65772e6a6f75726e616c2e68656c70", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e7377697463682e627574746f6e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e7377697463682e636f6e6669726d", &[arg_s("path")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e7377697463682e636f6e6669726d2e7469746c65", &[arg_s("path")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e7377697463682e746f2e6a6f75726e616c", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636b2e616374696f6e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636b2e626f6479", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636b2e636c656172", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636b2e6661696c6564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636b2e6f6666", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6c6f636b2e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6d61726b2e656d7074792e6e616d65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6d61726b2e6e616d65", &[arg_s("first"), arg_s("second"), arg_s("words")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6d61726b2e706c616365686f6c6465722e776f726473", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6d61726b2e756e617661696c61626c652e6e616d65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6d61726b2e756e617661696c61626c652e776f726473", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6d6f64656c732e646f776e6c6f6164696e67", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6d6f64656c732e6d697373696e67", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e636c6f73652e636f6e6669726d", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e636c6f73652e637461", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e636c6f736564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e636c6f7365642e68656c70", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e636c6f7365642e68656c702e77696e646f7773", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6661696c6564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6e6f742e726561636861626c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6f70656e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6f70656e2e6167656e7473", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6f70656e2e6167656e74732e77696e646f7773", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6f70656e2e637461", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6f70656e2e646972656374", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6f70656e2e6469726563742e77696e646f7773", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6f70656e2e756e74696c", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6f70656e2e756e74696c2e77696e646f7773", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6e657665722e636f6e6e6563746564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6e657665722e636f6e6e65637465642e706169726564", &[arg_s("date")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6f70656e2e6261636b7570", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6f70656e2e62726f77736572", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6f70656e2e66726573682e6c696e6b", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6f70656e2e6a6f75726e616c", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6f746865722e6163636f756e742e626f6479", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e6f746865722e6163636f756e742e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e706169722e746869732e7063", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e7061697265642e646f6e65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e7061697265642e68656164696e67", &[arg_s("label")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e7061697265642e68656164696e672e756e6e616d6564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e7061697265642e6e6f7465", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e7061697265642e6e6f74652e616e797768657265", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e7061697265642e6e6f74652e746869732e7063", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e7061697265642e72656d6f76652e6661696c6564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e7061697265642e72656d6f766564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e7061697265642e756e70616972", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e70616972696e672e636c6f736564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e70616972696e672e636f6465", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e70616972696e672e6661696c65642e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e70616972696e672e696e737472756374696f6e73", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e70616972696e672e6f70656e696e67", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e70616972696e672e746869732e7063", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e70616972696e672e746869732e70632e636f7079", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e70616e65732e6261636b7570", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e70616e65732e64657669636573", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e70616e65732e686f6d65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e70616e65732e6a6f75726e616c", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e70616e65732e72756e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e70616e65732e73746172747570", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e70616e65732e75706461746573", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e706565722e6a6f75726e616c73", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e71756974", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e7175697474696e67", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e72656c61792e7365747570", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e72656d6f7665", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e72656d6f76652e626f6479", &[arg_s("name")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e72656d6f76652e6661696c6564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e72656d6f76652e7469746c65", &[arg_s("name")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e72657374617274", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e72756e2e73746174652e6c696e6b", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e6170702e7465726d", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e6170702e74657874", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e62616e64", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e666974732e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e666f6c6465722e6c6162656c", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e666f6c6465722e6f7665726c617073", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e666f6c6465722e74657874", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e666f6c6465722e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e676f2e6261636b2e746f2e6a6f75726e616c", &[arg_s("path")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e6a6f75726e616c2e7465726d", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e6a6f75726e616c2e74657874", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e6c6f63616c2e64657363", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e6f6e2e746869732e7063", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e726573746f72652e66726f6d2e6261636b7570", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e7369676e2e696e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e7374617274", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e73746570", &[arg_s("n")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e73746f70706564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e7375627469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e7468696e6b696e672e6c656164", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e7468696e6b696e672e7465726d", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e7468696e6b696e672e74657874", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e7468696e6b696e672e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73657475702e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73686f772e696e2e6578706c6f726572", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e7369676e696e2e6661696c6564", &[]),
    MessageDesc { key: "m6a6f75726e616c2e77696e646f77732e73697a652e6279746573", args: &[arg_c("quantity", -2147483648, 2147483647)], intent: Intent::Cardinal { selector_idx: 0, inline_selectors: &[] } },
    text_msg("m6a6f75726e616c2e77696e646f77732e73697a652e6762", &[arg_s("value")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73697a652e6b62", &[arg_s("value")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73697a652e6d62", &[arg_s("value")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73697a652e7462", &[arg_s("value")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e7374617274", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73746172742e61742e7369676e2e696e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e737461727475702e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e7374617475732e6661696c6564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73746570732e627261696e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73746570732e646f63746f72", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73746570732e696e7374616c6c2e6d6f64656c73", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73746570732e6a6f75726e616c", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73746570732e73657276696365", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e73746f70", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e7472792e616761696e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e756e6b6e6f776e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e756e6e616d65642e646576696365", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6175746f2e636865636b", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6175746f2e646f776e6c6f6164", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6175746f6d61746963", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e617661696c61626c652e7375627469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e617661696c61626c652e7469746c65", &[arg_s("target")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e636865636b2e616761696e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e636865636b2e6e6f77", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e636865636b696e67", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e636865636b696e672e776974682e646f776e6c6f61646564", &[arg_s("downloaded")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e646179", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e646566657272616c2e6d657465726564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e646566657272616c2e72657374726963746564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e646566657272616c2e726f616d696e67", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e646566657272616c2e756e6b6e6f776e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e646f776e6c6f6164", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e646f776e6c6f6164696e672e72657461696e732e646f776e6c6f61646564", &[arg_s("downloaded")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e646f776e6c6f6164696e672e7469746c65", &[arg_s("target")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e636865636b2e626f6479", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e636865636b2e72657461696e65642e626f6479", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e636865636b2e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e646f776e6c6f61642e626f6479", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e646f776e6c6f61642e72657461696e65642e626f6479", &[arg_s("downloaded")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e646f776e6c6f61642e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e696e7374616c6c2e626f6479", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e696e7374616c6c2e6d697373696e67", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e696e7374616c6c2e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e73746f702e626f6479", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6661696c7572652e73746f702e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e686561646572", &[arg_s("version")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e686f772e6f6674656e", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e696e7374616c6c", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e696e7374616c6c696e672e7375627469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e696e7374616c6c696e672e7469746c65", &[arg_s("downloaded")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6a7573742e6e6f77", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6c6173742e636865636b6564", &[arg_s("relative")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6d6f6e7468", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e6e657665722e636865636b6564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e70726976616379", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e72656164792e7469746c65", &[arg_s("downloaded")]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e72657472792e636865636b", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e72657472792e646f776e6c6f6164", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e756e617661696c61626c652e7375627469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e756e617661696c61626c652e7469746c65", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e75702e746f2e64617465", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e757064617465732e7765656b", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e776861742e68617070656e6564", &[]),
    text_msg("m6a6f75726e616c2e77696e646f77732e796f75722e64657669636573", &[]),
];

fn prepare_message(
    desc: &MessageDesc,
    args: &[(&str, Value)],
    cardinal_rule: Option<&str>,
) -> Result<(&'static str, FluentArgs<'static>), RenderError> {
    for (name, _) in args {
        if !desc.args.iter().any(|arg| arg.name == *name) {
            return Err(RenderError::UnknownArgument((*name).to_string()));
        }
    }
    let mut f_args = FluentArgs::new();
    let mut enum_selector: Option<&str> = None;
    let mut numeric_values: Vec<(usize, i64)> = Vec::new();
    let track_numeric = matches!(desc.intent, Intent::Cardinal { .. });

    for (idx, arg) in desc.args.iter().enumerate() {
        let val = &args
            .iter()
            .find(|(n, _)| *n == arg.name)
            .ok_or_else(|| RenderError::MissingArgument(arg.name.to_string()))?
            .1;
        match arg.kind {
            ArgType::String => match val {
                Value::String(s) => {
                    if matches!(desc.intent, Intent::Enum { selector_idx, .. } if selector_idx == idx) {
                        enum_selector = Some(*s);
                    }
                    f_args.set(arg.name, FluentValue::from((*s).to_string()));
                }
                _ => return Err(RenderError::InvalidArgumentType(arg.name.to_string())),
            },
            ArgType::Boolean => match val {
                Value::Boolean(b) => {
                    f_args.set(arg.name, FluentValue::from(if *b { "true" } else { "false" }));
                }
                _ => return Err(RenderError::InvalidArgumentType(arg.name.to_string())),
            },
            ArgType::Integer => match val {
                Value::Integer(i) => {
                    if *i < arg.min || *i > arg.max {
                        return Err(RenderError::OutOfRange(arg.name.to_string()));
                    }
                    if track_numeric {
                        numeric_values.push((idx, *i));
                    }
                    f_args.set(arg.name, FluentValue::from(*i));
                }
                _ => return Err(RenderError::InvalidArgumentType(arg.name.to_string())),
            },
            ArgType::Cardinal => match val {
                Value::Cardinal(c) => {
                    if *c < arg.min || *c > arg.max {
                        return Err(RenderError::OutOfRange(arg.name.to_string()));
                    }
                    if track_numeric {
                        numeric_values.push((idx, *c));
                    }
                    f_args.set(arg.name, FluentValue::from(*c));
                }
                _ => return Err(RenderError::InvalidArgumentType(arg.name.to_string())),
            },
        }
    }

    match desc.intent {
        Intent::Text => Ok((desc.key, f_args)),
        Intent::Enum {
            variants,
            default_key,
            ..
        } => {
            let selected = enum_selector.ok_or(RenderError::FormatFailed)?;
            let target_key = variants
                .iter()
                .find(|(variant, _)| *variant == selected)
                .map_or(default_key, |(_, key)| *key);
            Ok((target_key, f_args))
        }
        Intent::Cardinal {
            selector_idx,
            inline_selectors,
        } => {
            let count = numeric_values
                .iter()
                .find(|(idx, _)| *idx == selector_idx)
                .map(|(_, value)| *value)
                .ok_or(RenderError::FormatFailed)?;
            f_args.set("i18nCategory", plural_category(cardinal_rule, count));
            for (inline_arg, inline_idx) in inline_selectors {
                let inline_count = numeric_values
                    .iter()
                    .find(|(idx, _)| *idx == *inline_idx)
                    .map(|(_, value)| *value)
                    .ok_or(RenderError::FormatFailed)?;
                f_args.set(*inline_arg, plural_category(cardinal_rule, inline_count));
            }
            Ok((desc.key, f_args))
        }
    }
}

fn decompress_lz4(input: &[u8]) -> Result<String, RenderError> {
    const MAX_DECOMPRESSED_BYTES: usize = 64 * 1024 * 1024;
    if input.len() < 4 {
        return Err(RenderError::FormatFailed);
    }
    let expected_len = u32::from_le_bytes([input[0], input[1], input[2], input[3]]) as usize;
    if expected_len > MAX_DECOMPRESSED_BYTES {
        return Err(RenderError::FormatFailed);
    }
    if expected_len == 0 {
        return if input.len() == 4 {
            Ok(String::new())
        } else {
            Err(RenderError::FormatFailed)
        };
    }
    let mut out = Vec::with_capacity(expected_len);
    let mut pos = 4usize;
    while pos < input.len() {
        if out.len() >= expected_len {
            return Err(RenderError::FormatFailed);
        }
        let token = input[pos];
        pos += 1;
        let mut lit_len = (token >> 4) as usize;
        if lit_len == 15 {
            loop {
                if pos >= input.len() {
                    return Err(RenderError::FormatFailed);
                }
                let extra = input[pos] as usize;
                pos += 1;
                lit_len = lit_len.checked_add(extra).ok_or(RenderError::FormatFailed)?;
                if extra != 255 {
                    break;
                }
            }
        }
        let lit_end = pos.checked_add(lit_len).ok_or(RenderError::FormatFailed)?;
        if lit_end > input.len() {
            return Err(RenderError::FormatFailed);
        }
        if out.len().checked_add(lit_len).is_none_or(|n| n > expected_len) {
            return Err(RenderError::FormatFailed);
        }
        out.extend_from_slice(&input[pos..lit_end]);
        pos = lit_end;
        if pos == input.len() {
            if (token & 0x0f) != 0 {
                return Err(RenderError::FormatFailed);
            }
            break;
        }
        if pos + 2 > input.len() {
            return Err(RenderError::FormatFailed);
        }
        let offset = u16::from_le_bytes([input[pos], input[pos + 1]]) as usize;
        pos += 2;
        if offset == 0 || offset > out.len() {
            return Err(RenderError::FormatFailed);
        }
        let mut match_len = (token & 0x0f) as usize + 4;
        if (token & 0x0f) == 15 {
            loop {
                if pos >= input.len() {
                    return Err(RenderError::FormatFailed);
                }
                let extra = input[pos] as usize;
                pos += 1;
                match_len = match_len.checked_add(extra).ok_or(RenderError::FormatFailed)?;
                if extra != 255 {
                    break;
                }
            }
        }
        if out.len().checked_add(match_len).is_none_or(|n| n > expected_len) {
            return Err(RenderError::FormatFailed);
        }
        let start = out.len() - offset;
        if offset >= match_len {
            out.extend_from_within(start..start + match_len);
        } else {
            for i in 0..match_len {
                let b = out[start + i];
                out.push(b);
            }
        }
    }
    if out.len() != expected_len {
        return Err(RenderError::FormatFailed);
    }
    String::from_utf8(out).map_err(|_| RenderError::FormatFailed)
}

fn load_bundle(compressed: &[u8], use_isolating: bool) -> Result<FluentBundle<FluentResource>, RenderError> {
    let ftl = decompress_lz4(compressed)?;
    let lang = "und".parse().map_err(|_| RenderError::FormatFailed)?;
    let mut bundle = FluentBundle::new_concurrent(vec![lang]);
    bundle.set_use_isolating(use_isolating);
    let _ = bundle.add_builtins();
    let resource = FluentResource::try_new(ftl).map_err(|_| RenderError::FormatFailed)?;
    bundle.add_resource(resource).map_err(|_| RenderError::FormatFailed)?;
    Ok(bundle)
}
