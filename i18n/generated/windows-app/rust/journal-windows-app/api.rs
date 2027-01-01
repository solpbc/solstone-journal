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
    m6a6f75726e616c2e77696e646f77732e6572726f722e636c692e72756e2e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e6572726f722e646f776e6c6f61642e6368616e676564,
    m6a6f75726e616c2e77696e646f77732e6572726f722e666c6f772e696e74656e74,
    m6a6f75726e616c2e77696e646f77732e6572726f722e666f6c6465722e6d697373696e67,
    m6a6f75726e616c2e77696e646f77732e6572726f722e666f6c6465722e7069636b65722e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e6572726f722e666f6c6465722e7265717569726564,
    m6a6f75726e616c2e77696e646f77732e6572726f722e68616e646f66662e636c61696d6564,
    m6a6f75726e616c2e77696e646f77732e6572726f722e68616e646f66662e6469736d697373,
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
    m6a6f75726e616c2e77696e646f77732e6572726f722e6a6f75726e616c2e756e6578706563746564,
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
    m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e636f6e74696e756174696f6e2e756e7265616461626c65,
    m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e636f7079,
    m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e73657175656e6365,
    m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e7374617274,
    m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e73746172742e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e7374617465,
    m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e756e66696e6973686564,
    m6a6f75726e616c2e77696e646f77732e6572726f722e73657475702e77616974,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7368656c6c2e6f70656e,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7368656c6c2e6f70656e2e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7369676e696e2e6f70656e,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7369676e696e2e6f70656e2e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7369676e696e2e7772697465,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7369676e696e2e77726974652e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7374617475732e6d697373696e67,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7374617475732e736368656d61,
    m6a6f75726e616c2e77696e646f77732e6572726f722e737465702e73617665,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7465726d696e616c2e6f70656e,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7465726d696e616c2e6f70656e2e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7468696e6b696e672e63686f696365,
    m6a6f75726e616c2e77696e646f77732e6572726f722e7468696e6b696e672e756e617661696c61626c65,
    m6a6f75726e616c2e77696e646f77732e6572726f722e77696e646f772e6f70656e,
    m6a6f75726e616c2e77696e646f77732e6572726f722e77696e646f772e6f70656e2e67656e65726963,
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
    m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e68616e646f66662e63686f696365,
    m6a6f75726e616c2e77696e646f77732e6c6f636174696f6e2e68616e646f66662e6469736d697373,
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
    m6a6f75726e616c2e77696e646f77732e6e6574776f726b2e6c6f61642e6661696c6564,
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
    m6a6f75726e616c2e77696e646f77732e6f70656e2e706167652e616761696e,
    m6a6f75726e616c2e77696e646f77732e6f746865722e6163636f756e742e626f6479,
    m6a6f75726e616c2e77696e646f77732e6f746865722e6163636f756e742e7469746c65,
    m6a6f75726e616c2e77696e646f77732e706167652e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e706167652e70656e64696e67,
    m6a6f75726e616c2e77696e646f77732e706167652e756e6f70656e6564,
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
    m6a6f75726e616c2e77696e646f77732e73657475702e6e616d652e6572726f722e696e76616c6964,
    m6a6f75726e616c2e77696e646f77732e73657475702e6e616d652e6572726f722e70617468,
    m6a6f75726e616c2e77696e646f77732e73657475702e6e616d652e6572726f722e706c616365686f6c646572,
    m6a6f75726e616c2e77696e646f77732e73657475702e6e616d652e6572726f722e7265717569726564,
    m6a6f75726e616c2e77696e646f77732e73657475702e6e616d652e68656c70,
    m6a6f75726e616c2e77696e646f77732e73657475702e6e616d652e6c6162656c,
    m6a6f75726e616c2e77696e646f77732e73657475702e6e616d652e706c616365686f6c646572,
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
    m6a6f75726e616c2e77696e646f77732e7374617475732e7265747279696e67,
    m6a6f75726e616c2e77696e646f77732e73746570732e627261696e,
    m6a6f75726e616c2e77696e646f77732e73746570732e646f63746f72,
    m6a6f75726e616c2e77696e646f77732e73746570732e696e7374616c6c2e6d6f64656c73,
    m6a6f75726e616c2e77696e646f77732e73746570732e6a6f75726e616c,
    m6a6f75726e616c2e77696e646f77732e73746570732e73657276696365,
    m6a6f75726e616c2e77696e646f77732e73746f70,
    m6a6f75726e616c2e77696e646f77732e73746f702e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e7469746c65,
    m6a6f75726e616c2e77696e646f77732e7472792e616761696e,
    m6a6f75726e616c2e77696e646f77732e756e6b6e6f776e,
    m6a6f75726e616c2e77696e646f77732e756e6e616d65642e646576696365,
    m6a6f75726e616c2e77696e646f77732e757064617465732e616374696f6e2e6661696c6564,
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
    m6a6f75726e616c2e77696e646f77732e757064617465732e70726566732e736176652e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e757064617465732e70726976616379,
    m6a6f75726e616c2e77696e646f77732e757064617465732e72656164792e7469746c65,
    m6a6f75726e616c2e77696e646f77732e757064617465732e726573746f72652e6661696c6564,
    m6a6f75726e616c2e77696e646f77732e757064617465732e72657472792e636865636b,
    m6a6f75726e616c2e77696e646f77732e757064617465732e72657472792e646f776e6c6f6164,
    m6a6f75726e616c2e77696e646f77732e757064617465732e756e617661696c61626c652e7375627469746c65,
    m6a6f75726e616c2e77696e646f77732e757064617465732e756e617661696c61626c652e7469746c65,
    m6a6f75726e616c2e77696e646f77732e757064617465732e75702e746f2e64617465,
    m6a6f75726e616c2e77696e646f77732e757064617465732e7765656b,
    m6a6f75726e616c2e77696e646f77732e776861742e68617070656e6564,
    m6a6f75726e616c2e77696e646f77732e796f75722e64657669636573,
}

static FTL_0: &[u8] = include_bytes!("en-US.ftl.deflate");
static FTL_1: &[u8] = include_bytes!("es-419.ftl.deflate");
static FTL_2: &[u8] = include_bytes!("de.ftl.deflate");
static FTL_3: &[u8] = include_bytes!("it.ftl.deflate");
static FTL_4: &[u8] = include_bytes!("te.ftl.deflate");
static FTL_5: &[u8] = include_bytes!("th.ftl.deflate");
static FTL_6: &[u8] = include_bytes!("my.ftl.deflate");
static FTL_7: &[u8] = include_bytes!("hi.ftl.deflate");
static FTL_8: &[u8] = include_bytes!("zh-Hans.ftl.deflate");
static FTL_9: &[u8] = include_bytes!("fr.ftl.deflate");
static FTL_10: &[u8] = include_bytes!("pt-BR.ftl.deflate");
static FTL_11: &[u8] = include_bytes!("id.ftl.deflate");
static FTL_12: &[u8] = include_bytes!("ja.ftl.deflate");
static FTL_13: &[u8] = include_bytes!("ko.ftl.deflate");
static FTL_14: &[u8] = include_bytes!("mr.ftl.deflate");
static FTL_15: &[u8] = include_bytes!("vi.ftl.deflate");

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
        ("journal.windows.error.cli.run.failed", 41),
        ("journal.windows.error.download.changed", 42),
        ("journal.windows.error.flow.intent", 43),
        ("journal.windows.error.folder.missing", 44),
        ("journal.windows.error.folder.picker.failed", 45),
        ("journal.windows.error.folder.required", 46),
        ("journal.windows.error.handoff.claimed", 47),
        ("journal.windows.error.handoff.dismiss", 48),
        ("journal.windows.error.handoff.failed", 49),
        ("journal.windows.error.icon.bytes", 50),
        ("journal.windows.error.icon.count", 51),
        ("journal.windows.error.icon.empty", 52),
        ("journal.windows.error.icon.no.image", 53),
        ("journal.windows.error.icon.no.size", 54),
        ("journal.windows.error.icon.png", 55),
        ("journal.windows.error.icon.size", 56),
        ("journal.windows.error.journal.address", 57),
        ("journal.windows.error.journal.offline", 58),
        ("journal.windows.error.journal.response", 59),
        ("journal.windows.error.journal.unexpected", 60),
        ("journal.windows.error.mark.changed", 61),
        ("journal.windows.error.operation.busy", 62),
        ("journal.windows.error.page.unsupported", 63),
        ("journal.windows.error.pairing.link", 64),
        ("journal.windows.error.parameter.missing", 65),
        ("journal.windows.error.prefs.unreadable", 66),
        ("journal.windows.error.redirect", 67),
        ("journal.windows.error.request.unknown", 68),
        ("journal.windows.error.route.unknown", 69),
        ("journal.windows.error.runtime.missing", 70),
        ("journal.windows.error.setup.actions", 71),
        ("journal.windows.error.setup.continuation", 72),
        ("journal.windows.error.setup.continuation.unreadable", 73),
        ("journal.windows.error.setup.copy", 74),
        ("journal.windows.error.setup.sequence", 75),
        ("journal.windows.error.setup.start", 76),
        ("journal.windows.error.setup.start.failed", 77),
        ("journal.windows.error.setup.state", 78),
        ("journal.windows.error.setup.unfinished", 79),
        ("journal.windows.error.setup.wait", 80),
        ("journal.windows.error.shell.open", 81),
        ("journal.windows.error.shell.open.failed", 82),
        ("journal.windows.error.signin.open", 83),
        ("journal.windows.error.signin.open.failed", 84),
        ("journal.windows.error.signin.write", 85),
        ("journal.windows.error.signin.write.failed", 86),
        ("journal.windows.error.status.missing", 87),
        ("journal.windows.error.status.schema", 88),
        ("journal.windows.error.step.save", 89),
        ("journal.windows.error.terminal.open", 90),
        ("journal.windows.error.terminal.open.failed", 91),
        ("journal.windows.error.thinking.choice", 92),
        ("journal.windows.error.thinking.unavailable", 93),
        ("journal.windows.error.window.open", 94),
        ("journal.windows.error.window.open.generic", 95),
        ("journal.windows.health", 96),
        ("journal.windows.healthy", 97),
        ("journal.windows.home.line", 98),
        ("journal.windows.home.title", 99),
        ("journal.windows.journal.found", 100),
        ("journal.windows.last.seen", 101),
        ("journal.windows.last.seen.just.now", 102),
        ("journal.windows.last.seen.just.now.paired", 103),
        ("journal.windows.last.seen.paired", 104),
        ("journal.windows.last.seen.unknown", 105),
        ("journal.windows.last.seen.unknown.paired", 106),
        ("journal.windows.link.expired.body", 107),
        ("journal.windows.link.expired.title", 108),
        ("journal.windows.location", 109),
        ("journal.windows.location.handoff.choice", 110),
        ("journal.windows.location.handoff.dismiss", 111),
        ("journal.windows.location.leave.setup.confirm", 112),
        ("journal.windows.location.new.journal.hosted.share", 113),
        ("journal.windows.location.other.journals", 114),
        ("journal.windows.location.same.mark", 115),
        ("journal.windows.location.shared.hosted", 116),
        ("journal.windows.location.start.new.journal", 117),
        ("journal.windows.location.start.new.journal.confirm", 118),
        ("journal.windows.location.start.new.journal.confirm.title", 119),
        ("journal.windows.location.start.new.journal.help", 120),
        ("journal.windows.location.switch.button", 121),
        ("journal.windows.location.switch.confirm", 122),
        ("journal.windows.location.switch.confirm.title", 123),
        ("journal.windows.location.switch.to.journal", 124),
        ("journal.windows.location.title", 125),
        ("journal.windows.lock.action", 126),
        ("journal.windows.lock.body", 127),
        ("journal.windows.lock.clear", 128),
        ("journal.windows.lock.failed", 129),
        ("journal.windows.lock.off", 130),
        ("journal.windows.lock.title", 131),
        ("journal.windows.mark.empty.name", 132),
        ("journal.windows.mark.name", 133),
        ("journal.windows.mark.placeholder.words", 134),
        ("journal.windows.mark.unavailable.name", 135),
        ("journal.windows.mark.unavailable.words", 136),
        ("journal.windows.models.downloading", 137),
        ("journal.windows.models.missing", 138),
        ("journal.windows.network.close.confirm", 139),
        ("journal.windows.network.close.cta", 140),
        ("journal.windows.network.closed", 141),
        ("journal.windows.network.closed.help", 142),
        ("journal.windows.network.closed.help.windows", 143),
        ("journal.windows.network.failed", 144),
        ("journal.windows.network.load.failed", 145),
        ("journal.windows.network.not.reachable", 146),
        ("journal.windows.network.open", 147),
        ("journal.windows.network.open.agents", 148),
        ("journal.windows.network.open.agents.windows", 149),
        ("journal.windows.network.open.cta", 150),
        ("journal.windows.network.open.direct", 151),
        ("journal.windows.network.open.direct.windows", 152),
        ("journal.windows.network.open.until", 153),
        ("journal.windows.network.open.until.windows", 154),
        ("journal.windows.never.connected", 155),
        ("journal.windows.never.connected.paired", 156),
        ("journal.windows.open.backup", 157),
        ("journal.windows.open.browser", 158),
        ("journal.windows.open.fresh.link", 159),
        ("journal.windows.open.journal", 160),
        ("journal.windows.open.page.again", 161),
        ("journal.windows.other.account.body", 162),
        ("journal.windows.other.account.title", 163),
        ("journal.windows.page.failed", 164),
        ("journal.windows.page.pending", 165),
        ("journal.windows.page.unopened", 166),
        ("journal.windows.pair.this.pc", 167),
        ("journal.windows.paired.done", 168),
        ("journal.windows.paired.heading", 169),
        ("journal.windows.paired.heading.unnamed", 170),
        ("journal.windows.paired.note", 171),
        ("journal.windows.paired.note.anywhere", 172),
        ("journal.windows.paired.note.this.pc", 173),
        ("journal.windows.paired.remove.failed", 174),
        ("journal.windows.paired.removed", 175),
        ("journal.windows.paired.unpair", 176),
        ("journal.windows.pairing.closed", 177),
        ("journal.windows.pairing.code", 178),
        ("journal.windows.pairing.failed.title", 179),
        ("journal.windows.pairing.instructions", 180),
        ("journal.windows.pairing.opening", 181),
        ("journal.windows.pairing.this.pc", 182),
        ("journal.windows.pairing.this.pc.copy", 183),
        ("journal.windows.panes.backup", 184),
        ("journal.windows.panes.devices", 185),
        ("journal.windows.panes.home", 186),
        ("journal.windows.panes.journal", 187),
        ("journal.windows.panes.run", 188),
        ("journal.windows.panes.startup", 189),
        ("journal.windows.panes.updates", 190),
        ("journal.windows.peer.journals", 191),
        ("journal.windows.quit", 192),
        ("journal.windows.quitting", 193),
        ("journal.windows.relay.setup", 194),
        ("journal.windows.remove", 195),
        ("journal.windows.remove.body", 196),
        ("journal.windows.remove.failed", 197),
        ("journal.windows.remove.title", 198),
        ("journal.windows.restart", 199),
        ("journal.windows.run.state.link", 200),
        ("journal.windows.setup.app.term", 201),
        ("journal.windows.setup.app.text", 202),
        ("journal.windows.setup.band", 203),
        ("journal.windows.setup.fits.title", 204),
        ("journal.windows.setup.folder.label", 205),
        ("journal.windows.setup.folder.overlaps", 206),
        ("journal.windows.setup.folder.text", 207),
        ("journal.windows.setup.folder.title", 208),
        ("journal.windows.setup.go.back.to.journal", 209),
        ("journal.windows.setup.journal.term", 210),
        ("journal.windows.setup.journal.text", 211),
        ("journal.windows.setup.local.desc", 212),
        ("journal.windows.setup.name.error.invalid", 213),
        ("journal.windows.setup.name.error.path", 214),
        ("journal.windows.setup.name.error.placeholder", 215),
        ("journal.windows.setup.name.error.required", 216),
        ("journal.windows.setup.name.help", 217),
        ("journal.windows.setup.name.label", 218),
        ("journal.windows.setup.name.placeholder", 219),
        ("journal.windows.setup.on.this.pc", 220),
        ("journal.windows.setup.restore.from.backup", 221),
        ("journal.windows.setup.sign.in", 222),
        ("journal.windows.setup.start", 223),
        ("journal.windows.setup.step", 224),
        ("journal.windows.setup.stopped", 225),
        ("journal.windows.setup.subtitle", 226),
        ("journal.windows.setup.thinking.lead", 227),
        ("journal.windows.setup.thinking.term", 228),
        ("journal.windows.setup.thinking.text", 229),
        ("journal.windows.setup.thinking.title", 230),
        ("journal.windows.setup.title", 231),
        ("journal.windows.show.in.explorer", 232),
        ("journal.windows.signin.failed", 233),
        ("journal.windows.size.bytes", 234),
        ("journal.windows.size.gb", 235),
        ("journal.windows.size.kb", 236),
        ("journal.windows.size.mb", 237),
        ("journal.windows.size.tb", 238),
        ("journal.windows.start", 239),
        ("journal.windows.start.at.sign.in", 240),
        ("journal.windows.startup.title", 241),
        ("journal.windows.status.failed", 242),
        ("journal.windows.status.retrying", 243),
        ("journal.windows.steps.brain", 244),
        ("journal.windows.steps.doctor", 245),
        ("journal.windows.steps.install.models", 246),
        ("journal.windows.steps.journal", 247),
        ("journal.windows.steps.service", 248),
        ("journal.windows.stop", 249),
        ("journal.windows.stop.failed", 250),
        ("journal.windows.title", 251),
        ("journal.windows.try.again", 252),
        ("journal.windows.unknown", 253),
        ("journal.windows.unnamed.device", 254),
        ("journal.windows.updates.action.failed", 255),
        ("journal.windows.updates.auto.check", 256),
        ("journal.windows.updates.auto.download", 257),
        ("journal.windows.updates.automatic", 258),
        ("journal.windows.updates.available.subtitle", 259),
        ("journal.windows.updates.available.title", 260),
        ("journal.windows.updates.check.again", 261),
        ("journal.windows.updates.check.now", 262),
        ("journal.windows.updates.checking", 263),
        ("journal.windows.updates.checking.with.downloaded", 264),
        ("journal.windows.updates.day", 265),
        ("journal.windows.updates.deferral.metered", 266),
        ("journal.windows.updates.deferral.restricted", 267),
        ("journal.windows.updates.deferral.roaming", 268),
        ("journal.windows.updates.deferral.unknown", 269),
        ("journal.windows.updates.download", 270),
        ("journal.windows.updates.downloading.retains.downloaded", 271),
        ("journal.windows.updates.downloading.title", 272),
        ("journal.windows.updates.failure.check.body", 273),
        ("journal.windows.updates.failure.check.retained.body", 274),
        ("journal.windows.updates.failure.check.title", 275),
        ("journal.windows.updates.failure.download.body", 276),
        ("journal.windows.updates.failure.download.retained.body", 277),
        ("journal.windows.updates.failure.download.title", 278),
        ("journal.windows.updates.failure.install.body", 279),
        ("journal.windows.updates.failure.install.missing", 280),
        ("journal.windows.updates.failure.install.title", 281),
        ("journal.windows.updates.failure.stop.body", 282),
        ("journal.windows.updates.failure.stop.title", 283),
        ("journal.windows.updates.header", 284),
        ("journal.windows.updates.how.often", 285),
        ("journal.windows.updates.install", 286),
        ("journal.windows.updates.installing.subtitle", 287),
        ("journal.windows.updates.installing.title", 288),
        ("journal.windows.updates.just.now", 289),
        ("journal.windows.updates.last.checked", 290),
        ("journal.windows.updates.month", 291),
        ("journal.windows.updates.never.checked", 292),
        ("journal.windows.updates.prefs.save.failed", 293),
        ("journal.windows.updates.privacy", 294),
        ("journal.windows.updates.ready.title", 295),
        ("journal.windows.updates.restore.failed", 296),
        ("journal.windows.updates.retry.check", 297),
        ("journal.windows.updates.retry.download", 298),
        ("journal.windows.updates.unavailable.subtitle", 299),
        ("journal.windows.updates.unavailable.title", 300),
        ("journal.windows.updates.up.to.date", 301),
        ("journal.windows.updates.week", 302),
        ("journal.windows.what.happened", 303),
        ("journal.windows.your.devices", 304),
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
        ("pt-BR", false) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_10, false)), Some("one-zero-many"))
        }
        ("pt-BR", true) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_10, true)), Some("one-zero-many"))
        }
        ("id", false) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_11, false)), Some("other"))
        }
        ("id", true) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_11, true)), Some("other"))
        }
        ("ja", false) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_12, false)), Some("other"))
        }
        ("ja", true) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_12, true)), Some("other"))
        }
        ("ko", false) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_13, false)), Some("other"))
        }
        ("ko", true) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_13, true)), Some("other"))
        }
        ("mr", false) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_14, false)), Some("en"))
        }
        ("mr", true) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_14, true)), Some("en"))
        }
        ("vi", false) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_15, false)), Some("other"))
        }
        ("vi", true) => {
            static BUNDLE: OnceLock<Result<FluentBundle<FluentResource>, RenderError>> = OnceLock::new();
            (BUNDLE.get_or_init(|| load_bundle(FTL_15, true)), Some("other"))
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
    text_msg("k0", &[]),
    text_msg("k1", &[]),
    text_msg("k2", &[]),
    text_msg("k3", &[]),
    text_msg("k4", &[]),
    text_msg("k5", &[]),
    text_msg("k6", &[]),
    text_msg("k7", &[]),
    text_msg("k8", &[]),
    text_msg("k9", &[]),
    text_msg("k10", &[]),
    text_msg("k11", &[]),
    text_msg("k12", &[]),
    text_msg("k13", &[]),
    text_msg("k14", &[]),
    text_msg("k15", &[]),
    text_msg("k16", &[]),
    text_msg("k17", &[]),
    text_msg("k18", &[]),
    text_msg("k19", &[]),
    text_msg("k20", &[arg_s("time")]),
    text_msg("k21", &[]),
    text_msg("k22", &[]),
    text_msg("k23", &[]),
    text_msg("k24", &[]),
    text_msg("k25", &[]),
    text_msg("k26", &[]),
    text_msg("k27", &[]),
    text_msg("k28", &[]),
    text_msg("k29", &[]),
    text_msg("k30", &[]),
    text_msg("k31", &[]),
    text_msg("k32", &[]),
    text_msg("k33", &[]),
    text_msg("k34", &[]),
    text_msg("k35", &[]),
    text_msg("k36", &[]),
    text_msg("k37", &[arg_s("done"), arg_s("total")]),
    text_msg("k38", &[]),
    text_msg("k39", &[]),
    text_msg("k40", &[arg_s("error")]),
    text_msg("k41", &[]),
    text_msg("k42", &[]),
    text_msg("k43", &[arg_s("intent")]),
    text_msg("k44", &[]),
    text_msg("k45", &[]),
    text_msg("k46", &[]),
    text_msg("k47", &[]),
    text_msg("k48", &[]),
    text_msg("k49", &[]),
    text_msg("k50", &[]),
    text_msg("k51", &[]),
    text_msg("k52", &[]),
    text_msg("k53", &[]),
    text_msg("k54", &[]),
    text_msg("k55", &[arg_s("side")]),
    text_msg("k56", &[arg_s("side")]),
    text_msg("k57", &[]),
    text_msg("k58", &[]),
    text_msg("k59", &[arg_s("status")]),
    text_msg("k60", &[]),
    text_msg("k61", &[]),
    text_msg("k62", &[]),
    text_msg("k63", &[]),
    text_msg("k64", &[]),
    text_msg("k65", &[]),
    text_msg("k66", &[]),
    text_msg("k67", &[]),
    text_msg("k68", &[arg_s("command")]),
    text_msg("k69", &[arg_s("method"), arg_s("path")]),
    text_msg("k70", &[]),
    text_msg("k71", &[]),
    text_msg("k72", &[]),
    text_msg("k73", &[]),
    text_msg("k74", &[arg_s("error")]),
    text_msg("k75", &[]),
    text_msg("k76", &[arg_s("error")]),
    text_msg("k77", &[]),
    text_msg("k78", &[]),
    text_msg("k79", &[]),
    text_msg("k80", &[arg_s("error")]),
    text_msg("k81", &[arg_s("target")]),
    text_msg("k82", &[]),
    text_msg("k83", &[arg_s("opened")]),
    text_msg("k84", &[]),
    text_msg("k85", &[arg_s("result")]),
    text_msg("k86", &[]),
    text_msg("k87", &[]),
    text_msg("k88", &[arg_s("schema")]),
    text_msg("k89", &[]),
    text_msg("k90", &[arg_s("error")]),
    text_msg("k91", &[]),
    text_msg("k92", &[]),
    text_msg("k93", &[]),
    text_msg("k94", &[arg_s("reason")]),
    text_msg("k95", &[]),
    text_msg("k96", &[]),
    text_msg("k97", &[]),
    text_msg("k98", &[]),
    text_msg("k99", &[]),
    text_msg("k100", &[]),
    text_msg("k101", &[arg_s("relative")]),
    text_msg("k102", &[]),
    text_msg("k103", &[arg_s("date")]),
    text_msg("k104", &[arg_s("relative"), arg_s("date")]),
    text_msg("k105", &[]),
    text_msg("k106", &[arg_s("date")]),
    text_msg("k107", &[]),
    text_msg("k108", &[]),
    text_msg("k109", &[]),
    text_msg("k110", &[]),
    text_msg("k111", &[]),
    text_msg("k112", &[]),
    text_msg("k113", &[]),
    text_msg("k114", &[]),
    text_msg("k115", &[]),
    text_msg("k116", &[arg_s("path")]),
    text_msg("k117", &[]),
    text_msg("k118", &[arg_s("path")]),
    text_msg("k119", &[]),
    text_msg("k120", &[]),
    text_msg("k121", &[]),
    text_msg("k122", &[arg_s("path")]),
    text_msg("k123", &[arg_s("path")]),
    text_msg("k124", &[]),
    text_msg("k125", &[]),
    text_msg("k126", &[]),
    text_msg("k127", &[]),
    text_msg("k128", &[]),
    text_msg("k129", &[]),
    text_msg("k130", &[]),
    text_msg("k131", &[]),
    text_msg("k132", &[]),
    text_msg("k133", &[arg_s("first"), arg_s("second"), arg_s("words")]),
    text_msg("k134", &[]),
    text_msg("k135", &[]),
    text_msg("k136", &[]),
    text_msg("k137", &[]),
    text_msg("k138", &[]),
    text_msg("k139", &[]),
    text_msg("k140", &[]),
    text_msg("k141", &[]),
    text_msg("k142", &[]),
    text_msg("k143", &[]),
    text_msg("k144", &[]),
    text_msg("k145", &[]),
    text_msg("k146", &[]),
    text_msg("k147", &[]),
    text_msg("k148", &[]),
    text_msg("k149", &[]),
    text_msg("k150", &[]),
    text_msg("k151", &[]),
    text_msg("k152", &[]),
    text_msg("k153", &[]),
    text_msg("k154", &[]),
    text_msg("k155", &[]),
    text_msg("k156", &[arg_s("date")]),
    text_msg("k157", &[]),
    text_msg("k158", &[]),
    text_msg("k159", &[]),
    text_msg("k160", &[]),
    text_msg("k161", &[]),
    text_msg("k162", &[]),
    text_msg("k163", &[]),
    text_msg("k164", &[]),
    text_msg("k165", &[]),
    text_msg("k166", &[]),
    text_msg("k167", &[]),
    text_msg("k168", &[]),
    text_msg("k169", &[arg_s("label")]),
    text_msg("k170", &[]),
    text_msg("k171", &[]),
    text_msg("k172", &[]),
    text_msg("k173", &[]),
    text_msg("k174", &[]),
    text_msg("k175", &[]),
    text_msg("k176", &[]),
    text_msg("k177", &[]),
    text_msg("k178", &[]),
    text_msg("k179", &[]),
    text_msg("k180", &[]),
    text_msg("k181", &[]),
    text_msg("k182", &[]),
    text_msg("k183", &[]),
    text_msg("k184", &[]),
    text_msg("k185", &[]),
    text_msg("k186", &[]),
    text_msg("k187", &[]),
    text_msg("k188", &[]),
    text_msg("k189", &[]),
    text_msg("k190", &[]),
    text_msg("k191", &[]),
    text_msg("k192", &[]),
    text_msg("k193", &[]),
    text_msg("k194", &[]),
    text_msg("k195", &[]),
    text_msg("k196", &[arg_s("name")]),
    text_msg("k197", &[]),
    text_msg("k198", &[arg_s("name")]),
    text_msg("k199", &[]),
    text_msg("k200", &[]),
    text_msg("k201", &[]),
    text_msg("k202", &[]),
    text_msg("k203", &[]),
    text_msg("k204", &[]),
    text_msg("k205", &[]),
    text_msg("k206", &[]),
    text_msg("k207", &[]),
    text_msg("k208", &[]),
    text_msg("k209", &[arg_s("path")]),
    text_msg("k210", &[]),
    text_msg("k211", &[]),
    text_msg("k212", &[]),
    text_msg("k213", &[]),
    text_msg("k214", &[]),
    text_msg("k215", &[]),
    text_msg("k216", &[]),
    text_msg("k217", &[]),
    text_msg("k218", &[]),
    text_msg("k219", &[]),
    text_msg("k220", &[]),
    text_msg("k221", &[]),
    text_msg("k222", &[]),
    text_msg("k223", &[]),
    text_msg("k224", &[arg_s("n")]),
    text_msg("k225", &[]),
    text_msg("k226", &[]),
    text_msg("k227", &[]),
    text_msg("k228", &[]),
    text_msg("k229", &[]),
    text_msg("k230", &[]),
    text_msg("k231", &[]),
    text_msg("k232", &[]),
    text_msg("k233", &[]),
    MessageDesc { key: "k234", args: &[arg_c("quantity", -2147483648, 2147483647)], intent: Intent::Cardinal { selector_idx: 0, inline_selectors: &[] } },
    text_msg("k235", &[arg_s("value")]),
    text_msg("k236", &[arg_s("value")]),
    text_msg("k237", &[arg_s("value")]),
    text_msg("k238", &[arg_s("value")]),
    text_msg("k239", &[]),
    text_msg("k240", &[]),
    text_msg("k241", &[]),
    text_msg("k242", &[]),
    text_msg("k243", &[]),
    text_msg("k244", &[]),
    text_msg("k245", &[]),
    text_msg("k246", &[]),
    text_msg("k247", &[]),
    text_msg("k248", &[]),
    text_msg("k249", &[]),
    text_msg("k250", &[]),
    text_msg("k251", &[]),
    text_msg("k252", &[]),
    text_msg("k253", &[]),
    text_msg("k254", &[]),
    text_msg("k255", &[]),
    text_msg("k256", &[]),
    text_msg("k257", &[]),
    text_msg("k258", &[]),
    text_msg("k259", &[]),
    text_msg("k260", &[arg_s("target")]),
    text_msg("k261", &[]),
    text_msg("k262", &[]),
    text_msg("k263", &[]),
    text_msg("k264", &[arg_s("downloaded")]),
    text_msg("k265", &[]),
    text_msg("k266", &[]),
    text_msg("k267", &[]),
    text_msg("k268", &[]),
    text_msg("k269", &[]),
    text_msg("k270", &[]),
    text_msg("k271", &[arg_s("downloaded")]),
    text_msg("k272", &[arg_s("target")]),
    text_msg("k273", &[]),
    text_msg("k274", &[]),
    text_msg("k275", &[]),
    text_msg("k276", &[]),
    text_msg("k277", &[arg_s("downloaded")]),
    text_msg("k278", &[]),
    text_msg("k279", &[]),
    text_msg("k280", &[]),
    text_msg("k281", &[]),
    text_msg("k282", &[]),
    text_msg("k283", &[]),
    text_msg("k284", &[arg_s("version")]),
    text_msg("k285", &[]),
    text_msg("k286", &[]),
    text_msg("k287", &[]),
    text_msg("k288", &[arg_s("downloaded")]),
    text_msg("k289", &[]),
    text_msg("k290", &[arg_s("relative")]),
    text_msg("k291", &[]),
    text_msg("k292", &[]),
    text_msg("k293", &[]),
    text_msg("k294", &[]),
    text_msg("k295", &[arg_s("downloaded")]),
    text_msg("k296", &[]),
    text_msg("k297", &[]),
    text_msg("k298", &[]),
    text_msg("k299", &[]),
    text_msg("k300", &[]),
    text_msg("k301", &[]),
    text_msg("k302", &[]),
    text_msg("k303", &[]),
    text_msg("k304", &[]),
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

fn decompress_deflate(input: &[u8]) -> Result<String, RenderError> {
    const MAX_OUT: usize = 64 * 1024 * 1024;
    const LUT_BITS: u32 = 9;
    const LUT_SIZE: usize = 1 << LUT_BITS;
    const LUT_MASK: u32 = (LUT_SIZE as u32) - 1;
    const LEN_BASE: [usize; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258,
    ];
    const LEN_EXTRA: [u32; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    const DIST_BASE: [usize; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
        2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
    ];
    const DIST_EXTRA: [u32; 30] = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
        13, 13,
    ];
    const CL_ORDER: [usize; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];

    struct BitReader<'a> {
        data: &'a [u8],
        pos: usize,
        buf: u64,
        bits: u32,
    }
    impl<'a> BitReader<'a> {
        #[inline]
        fn ensure(&mut self, n: u32) -> bool {
            while self.bits < n && self.pos < self.data.len() {
                self.buf |= (self.data[self.pos] as u64) << self.bits;
                self.pos += 1;
                self.bits += 8;
            }
            self.bits >= n
        }
        #[inline]
        fn read_bits(&mut self, n: u32) -> Result<u32, RenderError> {
            if n == 0 {
                return Ok(0);
            }
            if !self.ensure(n) {
                return Err(RenderError::FormatFailed);
            }
            let val = (self.buf as u32) & ((1u32 << n) - 1);
            self.buf >>= n;
            self.bits -= n;
            Ok(val)
        }
        fn align_to_byte(&mut self) {
            let drop = self.bits & 7;
            self.buf >>= drop;
            self.bits -= drop;
        }
        fn read_aligned_u16(&mut self) -> Result<u16, RenderError> {
            let lo = self.read_bits(8)? as u16;
            let hi = self.read_bits(8)? as u16;
            Ok(lo | (hi << 8))
        }
        fn read_aligned_slice(&mut self, len: usize) -> Result<&'a [u8], RenderError> {
            self.align_to_byte();
            let buffered_bytes = (self.bits / 8) as usize;
            self.pos -= buffered_bytes;
            self.buf = 0;
            self.bits = 0;
            let end = self.pos.checked_add(len).ok_or(RenderError::FormatFailed)?;
            if end > self.data.len() {
                return Err(RenderError::FormatFailed);
            }
            let slice = &self.data[self.pos..end];
            self.pos = end;
            Ok(slice)
        }
        fn has_trailing_bytes(&self) -> bool {
            ((self.data.len() - self.pos) + (self.bits / 8) as usize) > 0
        }
    }

    struct HuffTree {
        counts: [u16; 16],
        symbols: Vec<u16>,
        lut: Vec<u32>,
        empty: bool,
    }
    impl HuffTree {
        fn build(
            lengths: &[u8],
            allow_empty: bool,
            allow_single_len1: bool,
        ) -> Result<Self, RenderError> {
            let mut counts = [0u16; 16];
            let mut used = 0usize;
            for &l in lengths {
                if l > 15 {
                    return Err(RenderError::FormatFailed);
                }
                if l > 0 {
                    counts[l as usize] += 1;
                    used += 1;
                }
            }
            if used == 0 {
                return if allow_empty {
                    Ok(Self {
                        counts,
                        symbols: Vec::new(),
                        lut: Vec::new(),
                        empty: true,
                    })
                } else {
                    Err(RenderError::FormatFailed)
                };
            }
            let mut left = 1i32;
            for &c in &counts[1..=15] {
                left = (left << 1) - (c as i32);
                if left < 0 {
                    return Err(RenderError::FormatFailed);
                }
            }
            if left > 0 && !(allow_single_len1 && used == 1 && counts[1] == 1) {
                return Err(RenderError::FormatFailed);
            }
            let mut offsets = [0usize; 16];
            let mut sum = 0usize;
            for bits in 1..=15 {
                offsets[bits] = sum;
                sum += counts[bits] as usize;
            }
            let mut symbols = vec![0u16; sum];
            let mut cursor = offsets;
            for (sym, &l) in lengths.iter().enumerate() {
                if l > 0 {
                    symbols[cursor[l as usize]] = sym as u16;
                    cursor[l as usize] += 1;
                }
            }
            let mut lut = vec![0u32; LUT_SIZE];
            let mut code = 0u32;
            let mut sym_idx = 0usize;
            for (bits, &count) in counts
                .iter()
                .enumerate()
                .take(LUT_BITS as usize + 1)
                .skip(1)
            {
                let c = count as usize;
                for _ in 0..c {
                    let sym = symbols[sym_idx] as u32;
                    sym_idx += 1;
                    let mut rev = 0u32;
                    let mut tmp = code;
                    for _ in 0..bits {
                        rev = (rev << 1) | (tmp & 1);
                        tmp >>= 1;
                    }
                    let step = 1usize << bits;
                    let entry = ((bits as u32) << 16) | sym;
                    let mut fill = rev as usize;
                    while fill < LUT_SIZE {
                        lut[fill] = entry;
                        fill += step;
                    }
                    code += 1;
                }
                code <<= 1;
            }
            Ok(Self {
                counts,
                symbols,
                lut,
                empty: false,
            })
        }

        #[inline]
        fn decode(&self, br: &mut BitReader<'_>) -> Result<u16, RenderError> {
            if self.empty {
                return Err(RenderError::FormatFailed);
            }
            if br.bits < LUT_BITS {
                br.ensure(LUT_BITS);
            }
            if br.bits > 0 {
                let entry = self.lut[(br.buf as u32 & LUT_MASK) as usize];
                let len = entry >> 16;
                if len > 0 && len <= br.bits {
                    br.buf >>= len;
                    br.bits -= len;
                    return Ok((entry & 0xffff) as u16);
                }
            }
            let mut code = 0i32;
            let mut first = 0i32;
            let mut index = 0usize;
            for bits in 1..=15 {
                code |= br.read_bits(1)? as i32;
                let count = self.counts[bits] as i32;
                if code - count < first {
                    return Ok(self.symbols[index + (code - first) as usize]);
                }
                index += count as usize;
                first = (first + count) << 1;
                code <<= 1;
            }
            Err(RenderError::FormatFailed)
        }
    }

    let mut br = BitReader {
        data: input,
        pos: 0,
        buf: 0,
        bits: 0,
    };
    let mut out = Vec::new();
    let mut fixed_trees: Option<(HuffTree, HuffTree)> = None;

    loop {
        let bfinal = br.read_bits(1)?;
        let btype = br.read_bits(2)?;
        match btype {
            0 => {
                br.align_to_byte();
                let len = br.read_aligned_u16()? as usize;
                let nlen = br.read_aligned_u16()?;
                if (len as u16) != !nlen {
                    return Err(RenderError::FormatFailed);
                }
                if out.len().checked_add(len).is_none_or(|n| n > MAX_OUT) {
                    return Err(RenderError::FormatFailed);
                }
                let raw = br.read_aligned_slice(len)?;
                out.extend_from_slice(raw);
            }
            1 | 2 => {
                let dyn_trees;
                let (ll_tree, dist_tree) = if btype == 1 {
                    let (ll, dist) = fixed_trees.get_or_insert_with(|| {
                        let mut ll_lens = [0u8; 288];
                        ll_lens[0..144].fill(8);
                        ll_lens[144..256].fill(9);
                        ll_lens[256..280].fill(7);
                        ll_lens[280..288].fill(8);
                        let dist_lens = [5u8; 32];
                        (
                            HuffTree::build(&ll_lens, false, false).expect("fixed ll"),
                            HuffTree::build(&dist_lens, false, false).expect("fixed dist"),
                        )
                    });
                    (&*ll, &*dist)
                } else {
                    let hlit = br.read_bits(5)? as usize + 257;
                    let hdist = br.read_bits(5)? as usize + 1;
                    let hclen = br.read_bits(4)? as usize + 4;
                    if hlit > 286 || hdist > 30 {
                        return Err(RenderError::FormatFailed);
                    }
                    let mut cl_lens = [0u8; 19];
                    for &sym in &CL_ORDER[..hclen] {
                        cl_lens[sym] = br.read_bits(3)? as u8;
                    }
                    let cl_tree = HuffTree::build(&cl_lens, false, true)?;
                    let total = hlit + hdist;
                    let mut all_lens = Vec::with_capacity(total);
                    while all_lens.len() < total {
                        let sym = cl_tree.decode(&mut br)?;
                        match sym {
                            0..=15 => all_lens.push(sym as u8),
                            16 => {
                                let &prev = all_lens.last().ok_or(RenderError::FormatFailed)?;
                                let rep = br.read_bits(2)? as usize + 3;
                                if all_lens.len() + rep > total {
                                    return Err(RenderError::FormatFailed);
                                }
                                all_lens.resize(all_lens.len() + rep, prev);
                            }
                            17 => {
                                let rep = br.read_bits(3)? as usize + 3;
                                if all_lens.len() + rep > total {
                                    return Err(RenderError::FormatFailed);
                                }
                                all_lens.resize(all_lens.len() + rep, 0);
                            }
                            18 => {
                                let rep = br.read_bits(7)? as usize + 11;
                                if all_lens.len() + rep > total {
                                    return Err(RenderError::FormatFailed);
                                }
                                all_lens.resize(all_lens.len() + rep, 0);
                            }
                            _ => return Err(RenderError::FormatFailed),
                        }
                    }
                    if all_lens.get(256).copied().unwrap_or(0) == 0 {
                        return Err(RenderError::FormatFailed);
                    }
                    let ll = HuffTree::build(&all_lens[..hlit], false, true)?;
                    let dist = HuffTree::build(&all_lens[hlit..], true, true)?;
                    dyn_trees = (ll, dist);
                    (&dyn_trees.0, &dyn_trees.1)
                };

                loop {
                    let sym = ll_tree.decode(&mut br)?;
                    match sym {
                        0..=255 => {
                            if out.len() >= MAX_OUT {
                                return Err(RenderError::FormatFailed);
                            }
                            out.push(sym as u8);
                        }
                        256 => break,
                        257..=285 => {
                            let lidx = (sym - 257) as usize;
                            let mlen = LEN_BASE[lidx] + br.read_bits(LEN_EXTRA[lidx])? as usize;
                            let dsym = dist_tree.decode(&mut br)?;
                            if dsym >= 30 {
                                return Err(RenderError::FormatFailed);
                            }
                            let didx = dsym as usize;
                            let dist = DIST_BASE[didx] + br.read_bits(DIST_EXTRA[didx])? as usize;
                            if dist == 0 || dist > out.len() {
                                return Err(RenderError::FormatFailed);
                            }
                            if out.len().checked_add(mlen).is_none_or(|n| n > MAX_OUT) {
                                return Err(RenderError::FormatFailed);
                            }
                            let start = out.len() - dist;
                            if dist >= mlen {
                                out.extend_from_within(start..start + mlen);
                            } else {
                                out.reserve(mlen);
                                for i in 0..mlen {
                                    let b = out[start + i];
                                    out.push(b);
                                }
                            }
                        }
                        _ => return Err(RenderError::FormatFailed),
                    }
                }
            }
            _ => return Err(RenderError::FormatFailed),
        }
        if bfinal == 1 {
            break;
        }
    }

    if br.has_trailing_bytes() {
        return Err(RenderError::FormatFailed);
    }
    String::from_utf8(out).map_err(|_| RenderError::FormatFailed)
}

fn load_bundle(compressed: &[u8], use_isolating: bool) -> Result<FluentBundle<FluentResource>, RenderError> {
    let ftl = decompress_deflate(compressed)?;
    let lang = "und".parse().map_err(|_| RenderError::FormatFailed)?;
    let mut bundle = FluentBundle::new_concurrent(vec![lang]);
    bundle.set_use_isolating(use_isolating);
    let _ = bundle.add_builtins();
    let resource = FluentResource::try_new(ftl).map_err(|_| RenderError::FormatFailed)?;
    bundle.add_resource(resource).map_err(|_| RenderError::FormatFailed)?;
    Ok(bundle)
}
