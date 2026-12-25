# ActionRecordOutcome

For a record with the result pending: the answer that was recorded later. The record itself never changes. null while no answer is recorded, and for every other record.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**result** | **str** |  | [optional] 
**record_id** | **str** |  | [optional] 
**recorded_at** | **datetime** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.action_record_outcome import ActionRecordOutcome

# TODO update the JSON string below
json = "{}"
# create an instance of ActionRecordOutcome from a JSON string
action_record_outcome_instance = ActionRecordOutcome.from_json(json)
# print the JSON string representation of the object
print(ActionRecordOutcome.to_json())

# convert the object into a dict
action_record_outcome_dict = action_record_outcome_instance.to_dict()
# create an instance of ActionRecordOutcome from a dict
action_record_outcome_from_dict = ActionRecordOutcome.from_dict(action_record_outcome_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


