# ActionRecord

## Properties
Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | [optional] 
**seq** | **Int** | Position in the organization&#39;s chain. | [optional] 
**kind** | **String** |  | [optional] 
**event** | **String** |  | [optional] 
**result** | **String** |  | [optional] 
**agentId** | **String** |  | [optional] 
**traceId** | **String** |  | [optional] 
**taskId** | **String** |  | [optional] 
**grantId** | **String** | The just-in-time request or the approval that the record belongs to, as type and id (jit_request:&lt;id&gt; or approval:&lt;id&gt;). The request, its answer, its token, each use and the reported tool calls carry the same value. null for every other record. | [optional] 
**ref** | **String** | The record that this record continues. A record of a just-in-time request or of an approval names the record of the request. A reported tool call names the decision or the use that allowed it. | [optional] 
**recordedAt** | **Date** |  | [optional] 
**signed** | **Bool** |  | [optional] 
**kid** | **String** | The key that signed the record. | [optional] 
**record** | **AnyCodable** | The record exactly as it was signed. | [optional] 
**recordHash** | **String** | sha256: and the SHA-256 of the signed bytes. The next record of the chain names it as prev. | [optional] 
**jws** | **String** | JWS compact serialization of the record. Returned for a single record; null while the signature is on its way. | [optional] 
**outcome** | [**ActionRecordOutcome**](ActionRecordOutcome.md) |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


