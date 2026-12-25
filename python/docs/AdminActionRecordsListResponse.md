# AdminActionRecordsListResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**List[ActionRecord]**](ActionRecord.md) |  | [optional] 
**next_before** | **int** | Pass as &#x60;before&#x60; for the next older page; null on the last page. | [optional] 
**waiting** | **int** | Records of the organization that are stored and do not have their position in the chain yet. They are not in &#x60;data&#x60;. Normally 0: a record waits only when the chain was busy at its decision, and then for a moment. | [optional] 
**resource_type** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_action_records_list_response import AdminActionRecordsListResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminActionRecordsListResponse from a JSON string
admin_action_records_list_response_instance = AdminActionRecordsListResponse.from_json(json)
# print the JSON string representation of the object
print(AdminActionRecordsListResponse.to_json())

# convert the object into a dict
admin_action_records_list_response_dict = admin_action_records_list_response_instance.to_dict()
# create an instance of AdminActionRecordsListResponse from a dict
admin_action_records_list_response_from_dict = AdminActionRecordsListResponse.from_dict(admin_action_records_list_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


