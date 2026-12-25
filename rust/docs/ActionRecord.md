# ActionRecord

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> |  | [optional]
**seq** | Option<**i32**> | Position in the organization's chain. | [optional]
**kind** | Option<**String**> |  | [optional]
**event** | Option<**String**> |  | [optional]
**result** | Option<**String**> |  | [optional]
**agent_id** | Option<**String**> |  | [optional]
**trace_id** | Option<**String**> |  | [optional]
**task_id** | Option<**String**> |  | [optional]
**grant_id** | Option<**String**> | The just-in-time request or the approval that the record belongs to, as type and id (jit_request:<id> or approval:<id>). The request, its answer, its token, each use and the reported tool calls carry the same value. null for every other record. | [optional]
**r#ref** | Option<**String**> | The record that this record continues. A record of a just-in-time request or of an approval names the record of the request. A reported tool call names the decision or the use that allowed it. | [optional]
**recorded_at** | Option<**String**> |  | [optional]
**signed** | Option<**bool**> |  | [optional]
**kid** | Option<**String**> | The key that signed the record. | [optional]
**record** | Option<[**serde_json::Value**](.md)> | The record exactly as it was signed. | [optional]
**record_hash** | Option<**String**> | sha256: and the SHA-256 of the signed bytes. The next record of the chain names it as prev. | [optional]
**jws** | Option<**String**> | JWS compact serialization of the record. Returned for a single record; null while the signature is on its way. | [optional]
**outcome** | Option<[**models::ActionRecordOutcome**](ActionRecord_outcome.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


