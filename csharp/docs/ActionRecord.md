# LumoAuth.ApiClient.Model.ActionRecord

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Id** | **string** |  | [optional] 
**Seq** | **int** | Position in the organization&#39;s chain. | [optional] 
**Kind** | **string** |  | [optional] 
**Event** | **string** |  | [optional] 
**Result** | **string** |  | [optional] 
**AgentId** | **string** |  | [optional] 
**TraceId** | **string** |  | [optional] 
**TaskId** | **string** |  | [optional] 
**GrantId** | **string** | The just-in-time request or the approval that the record belongs to, as type and id (jit_request:&lt;id&gt; or approval:&lt;id&gt;). The request, its answer, its token, each use and the reported tool calls carry the same value. null for every other record. | [optional] 
**Ref** | **string** | The record that this record continues. A record of a just-in-time request or of an approval names the record of the request. A reported tool call names the decision or the use that allowed it. | [optional] 
**RecordedAt** | **DateTime** |  | [optional] 
**Signed** | **bool** |  | [optional] 
**Kid** | **string** | The key that signed the record. | [optional] 
**Record** | **Object** | The record exactly as it was signed. | [optional] 
**RecordHash** | **string** | sha256: and the SHA-256 of the signed bytes. The next record of the chain names it as prev. | [optional] 
**Jws** | **string** | JWS compact serialization of the record. Returned for a single record; null while the signature is on its way. | [optional] 
**Outcome** | [**ActionRecordOutcome**](ActionRecordOutcome.md) |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

