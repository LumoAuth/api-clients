# ActionRecord


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **str** |  | [optional] 
**seq** | **int** | Position in the organization&#39;s chain. | [optional] 
**kind** | **str** |  | [optional] 
**event** | **str** |  | [optional] 
**result** | **str** |  | [optional] 
**agent_id** | **str** |  | [optional] 
**trace_id** | **str** |  | [optional] 
**task_id** | **str** |  | [optional] 
**grant_id** | **str** | The just-in-time request or the approval that the record belongs to, as type and id (jit_request:&lt;id&gt; or approval:&lt;id&gt;). The request, its answer, its token, each use and the reported tool calls carry the same value. null for every other record. | [optional] 
**ref** | **str** | The record that this record continues. A record of a just-in-time request or of an approval names the record of the request. A reported tool call names the decision or the use that allowed it. | [optional] 
**recorded_at** | **datetime** |  | [optional] 
**signed** | **bool** |  | [optional] 
**kid** | **str** | The key that signed the record. | [optional] 
**record** | **object** | The record exactly as it was signed. | [optional] 
**record_hash** | **str** | sha256: and the SHA-256 of the signed bytes. The next record of the chain names it as prev. | [optional] 
**jws** | **str** | JWS compact serialization of the record. Returned for a single record; null while the signature is on its way. | [optional] 
**outcome** | [**ActionRecordOutcome**](ActionRecordOutcome.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.action_record import ActionRecord

# TODO update the JSON string below
json = "{}"
# create an instance of ActionRecord from a JSON string
action_record_instance = ActionRecord.from_json(json)
# print the JSON string representation of the object
print(ActionRecord.to_json())

# convert the object into a dict
action_record_dict = action_record_instance.to_dict()
# create an instance of ActionRecord from a dict
action_record_from_dict = ActionRecord.from_dict(action_record_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


