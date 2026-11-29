// Copyright (C) 2026 Quant1X Team
// SPDX-License-Identifier: MIT

use crate::base::BinaryStream;

use super::super::super::command::*;
use super::super::super::protocol::{BaseFrame, RequestHeader, ResponseHeader};

// ============================================================
// CompanyCategory (STD_COMPANY_CATEGORY, 0x02cf)
// ============================================================

#[derive(Debug, Clone)]
pub struct CompanyCategoryRequest {
    req_header: RequestHeader,
    resp_header: ResponseHeader,
    pub content: String,
}

impl CompanyCategoryRequest {
    pub fn new() -> Self {
        Self {
            req_header: RequestHeader::new(STD_COMPANY_CATEGORY, FLAG_UNCOMPRESSED),
            resp_header: ResponseHeader::new(),
            content: String::new(),
        }
    }
}

impl Default for CompanyCategoryRequest {
    fn default() -> Self {
        Self::new()
    }
}

impl BaseFrame for CompanyCategoryRequest {
    fn request_header(&self) -> &RequestHeader {
        &self.req_header
    }
    fn request_header_mut(&mut self) -> &mut RequestHeader {
        &mut self.req_header
    }
    fn response_header(&self) -> &ResponseHeader {
        &self.resp_header
    }
    fn response_header_mut(&mut self) -> &mut ResponseHeader {
        &mut self.resp_header
    }

    fn serialize_request_body(&mut self) -> Vec<u8> {
        Vec::new()
    }

    fn deserialize_response_body(
        &mut self,
        data: &[u8],
    ) -> Result<(), crate::base::DeserializeError> {
        self.content = String::from_utf8_lossy(data).into_owned();
        Ok(())
    }
}

// ============================================================
// CompanyContent (STD_COMPANY_CONTENT, 0x02d0)
// ============================================================

#[derive(Debug, Clone)]
pub struct CompanyInfoContext {
    req_header: RequestHeader,
    resp_header: ResponseHeader,
    pub content: String,
}

impl CompanyInfoContext {
    pub fn new() -> Self {
        Self {
            req_header: RequestHeader::new(STD_COMPANY_CONTENT, FLAG_UNCOMPRESSED),
            resp_header: ResponseHeader::new(),
            content: String::new(),
        }
    }
}

impl Default for CompanyInfoContext {
    fn default() -> Self {
        Self::new()
    }
}

impl BaseFrame for CompanyInfoContext {
    fn request_header(&self) -> &RequestHeader {
        &self.req_header
    }
    fn request_header_mut(&mut self) -> &mut RequestHeader {
        &mut self.req_header
    }
    fn response_header(&self) -> &ResponseHeader {
        &self.resp_header
    }
    fn response_header_mut(&mut self) -> &mut ResponseHeader {
        &mut self.resp_header
    }

    fn serialize_request_body(&mut self) -> Vec<u8> {
        Vec::new()
    }

    fn deserialize_response_body(
        &mut self,
        data: &[u8],
    ) -> Result<(), crate::base::DeserializeError> {
        self.content = String::from_utf8_lossy(data).into_owned();
        Ok(())
    }
}
