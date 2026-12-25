# ActionRecordKeysResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**keys** | [**List[ActionRecordKeysResponseKeysItem]**](ActionRecordKeysResponseKeysItem.md) |  | 

## Example

```python
from lumoauth_api_client.models.action_record_keys_response import ActionRecordKeysResponse

# TODO update the JSON string below
json = "{}"
# create an instance of ActionRecordKeysResponse from a JSON string
action_record_keys_response_instance = ActionRecordKeysResponse.from_json(json)
# print the JSON string representation of the object
print(ActionRecordKeysResponse.to_json())

# convert the object into a dict
action_record_keys_response_dict = action_record_keys_response_instance.to_dict()
# create an instance of ActionRecordKeysResponse from a dict
action_record_keys_response_from_dict = ActionRecordKeysResponse.from_dict(action_record_keys_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


