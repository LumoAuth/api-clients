# ActionRecordKeysResponseKeysItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**kty** | **str** |  | 
**kid** | **str** |  | 
**use** | **str** |  | [optional] 
**alg** | **str** |  | 
**lumo_key_status** | **str** | active: signs now. rotated: replaced, still trusted for the records it signed. revoked: an administrator revoked it; treat its records with care. removed: the signing key was deleted. | [optional] 

## Example

```python
from lumoauth_api_client.models.action_record_keys_response_keys_item import ActionRecordKeysResponseKeysItem

# TODO update the JSON string below
json = "{}"
# create an instance of ActionRecordKeysResponseKeysItem from a JSON string
action_record_keys_response_keys_item_instance = ActionRecordKeysResponseKeysItem.from_json(json)
# print the JSON string representation of the object
print(ActionRecordKeysResponseKeysItem.to_json())

# convert the object into a dict
action_record_keys_response_keys_item_dict = action_record_keys_response_keys_item_instance.to_dict()
# create an instance of ActionRecordKeysResponseKeysItem from a dict
action_record_keys_response_keys_item_from_dict = ActionRecordKeysResponseKeysItem.from_dict(action_record_keys_response_keys_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


