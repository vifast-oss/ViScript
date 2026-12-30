// SPDX-License-Identifier: MIT OR Apache-2.0
use super::super::*;

pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    match id {
        // **ST-314a (VD-290)**: như `path.*` — `StdId` đi thẳng xuống `fs_net`, match vét cạn.
        id @ (StdId::FsAppend
        | StdId::FsCanonicalize
        | StdId::FsCopy
        | StdId::FsCopyAll
        | StdId::FsCurrentDir
        | StdId::FsExists
        | StdId::FsGlob
        | StdId::FsIsDir
        | StdId::FsIsFile
        | StdId::FsIsSymlink
        | StdId::FsTempDir
        | StdId::FsTempFile
        | StdId::FsList
        | StdId::FsMkdir
        | StdId::FsMkdirAll
        | StdId::FsModified
        | StdId::FsRead
        | StdId::FsReadBytes
        | StdId::FsReadRaw
        | StdId::FsReadJson
        | StdId::FsReadLines
        | StdId::FsReadLink
        | StdId::FsRemove
        | StdId::FsRemoveDir
        | StdId::FsRemoveAll
        | StdId::FsRename
        | StdId::FsReplace
        | StdId::FsSize
        | StdId::FsWalk
        | StdId::FsWrite
        | StdId::FsWriteBytes
        | StdId::FsWriteRaw
        | StdId::FsWriteJson
        | StdId::FsWriteLines
        | StdId::HttpGet
        | StdId::HttpGetTimeout
        | StdId::HttpGetBytes
        | StdId::HttpGetBytesTimeout
        | StdId::HttpGetRespBytes
        | StdId::HttpGetRespBytesTimeout
        | StdId::HttpGetRespBytesRedirect
        | StdId::HttpGetRespBytesRedirectTimeout
        | StdId::HttpGetJson
        | StdId::HttpGetJsonTimeout
        | StdId::HttpHead
        | StdId::HttpHeadTimeout
        | StdId::HttpGetResp
        | StdId::HttpGetRespTimeout
        | StdId::HttpRequest
        | StdId::HttpRequestTimeout
        | StdId::HttpRequestBytes
        | StdId::HttpRequestBytesTimeout
        | StdId::HttpPost
        | StdId::HttpPostJson
        | StdId::HttpPut
        | StdId::HttpPatch
        | StdId::HttpDelete
        | StdId::NetAccept
        | StdId::NetAcceptTimeout
        | StdId::NetClose
        | StdId::NetCloseListen
        | StdId::NetConnect
        | StdId::NetConnectTimeout
        | StdId::NetListen
        | StdId::NetLocalAddr
        | StdId::NetRead
        | StdId::NetWrite
        | StdId::NetUdpBind
        | StdId::NetUdpLocalAddr
        | StdId::NetUdpSendTo
        | StdId::NetUdpRecvFrom
        | StdId::NetUdpClose
        | StdId::NetResolve) => fs_net::dispatch::goi(host, id, args, span),
        _ => unreachable!("dispatch::fsnet::goi chỉ nhận StdId::Fs*/Net*/Http*"),
    }
}
