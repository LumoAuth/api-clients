

# ActionRecord


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**id** | **String** |  |  [optional] |
|**seq** | **Integer** | Position in the organization&#39;s chain. |  [optional] |
|**kind** | [**KindEnum**](#KindEnum) |  |  [optional] |
|**event** | [**EventEnum**](#EventEnum) |  |  [optional] |
|**result** | [**ResultEnum**](#ResultEnum) |  |  [optional] |
|**agentId** | **String** |  |  [optional] |
|**traceId** | **String** |  |  [optional] |
|**taskId** | **String** |  |  [optional] |
|**grantId** | **String** | The just-in-time request or the approval that the record belongs to, as type and id (jit_request:&lt;id&gt; or approval:&lt;id&gt;). The request, its answer, its token, each use and the reported tool calls carry the same value. null for every other record. |  [optional] |
|**ref** | **String** | The record that this record continues. A record of a just-in-time request or of an approval names the record of the request. A reported tool call names the decision or the use that allowed it. |  [optional] |
|**recordedAt** | **OffsetDateTime** |  |  [optional] |
|**signed** | **Boolean** |  |  [optional] |
|**kid** | **String** | The key that signed the record. |  [optional] |
|**record** | **Object** | The record exactly as it was signed. |  [optional] |
|**recordHash** | **String** | sha256: and the SHA-256 of the signed bytes. The next record of the chain names it as prev. |  [optional] |
|**jws** | **String** | JWS compact serialization of the record. Returned for a single record; null while the signature is on its way. |  [optional] |
|**outcome** | [**ActionRecordOutcome**](ActionRecordOutcome.md) |  |  [optional] |



## Enum: KindEnum

| Name | Value |
|---- | -----|
| DECISION | &quot;decision&quot; |
| REPORT | &quot;report&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: EventEnum

| Name | Value |
|---- | -----|
| TOKEN_ISSUED | &quot;token.issued&quot; |
| TOKEN_REFUSED | &quot;token.refused&quot; |
| ASK | &quot;ask&quot; |
| MCP_TOOL | &quot;mcp.tool&quot; |
| JIT_REQUEST | &quot;jit.request&quot; |
| JIT_DECISION | &quot;jit.decision&quot; |
| JIT_TOKEN | &quot;jit.token&quot; |
| APPROVAL_REQUEST | &quot;approval.request&quot; |
| APPROVAL_DECISION | &quot;approval.decision&quot; |
| GRANT_REDEEM | &quot;grant.redeem&quot; |
| LIMIT | &quot;limit&quot; |
| TOOL_CALL | &quot;tool_call&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: ResultEnum

| Name | Value |
|---- | -----|
| ISSUED | &quot;issued&quot; |
| ALLOWED | &quot;allowed&quot; |
| DENIED | &quot;denied&quot; |
| PENDING | &quot;pending&quot; |
| APPROVED | &quot;approved&quot; |
| REFUSED | &quot;refused&quot; |
| EXPIRED | &quot;expired&quot; |
| SUCCEEDED | &quot;succeeded&quot; |
| FAILED | &quot;failed&quot; |
| NOT_RUN | &quot;not_run&quot; |
| REPORTED | &quot;reported&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



