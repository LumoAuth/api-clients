# # ActionRecord

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **string** |  | [optional]
**seq** | **int** | Position in the organization&#39;s chain. | [optional]
**kind** | **string** |  | [optional]
**event** | **string** |  | [optional]
**result** | **string** |  | [optional]
**agentId** | **string** |  | [optional]
**traceId** | **string** |  | [optional]
**taskId** | **string** |  | [optional]
**grantId** | **string** | The just-in-time request or the approval that the record belongs to, as type and id (jit_request:&lt;id&gt; or approval:&lt;id&gt;). The request, its answer, its token, each use and the reported tool calls carry the same value. null for every other record. | [optional]
**ref** | **string** | The record that this record continues. A record of a just-in-time request or of an approval names the record of the request. A reported tool call names the decision or the use that allowed it. | [optional]
**recordedAt** | **\DateTime** |  | [optional]
**signed** | **bool** |  | [optional]
**kid** | **string** | The key that signed the record. | [optional]
**record** | **object** | The record exactly as it was signed. | [optional]
**recordHash** | **string** | sha256: and the SHA-256 of the signed bytes. The next record of the chain names it as prev. | [optional]
**jws** | **string** | JWS compact serialization of the record. Returned for a single record; null while the signature is on its way. | [optional]
**outcome** | [**\LumoAuth\ApiClient\Model\ActionRecordOutcome**](ActionRecordOutcome.md) |  | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
