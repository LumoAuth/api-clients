# AdminActionRecordsGetResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**ActionRecord**](ActionRecord.md) |  | [optional] 
**related** | [**List[ActionRecord]**](ActionRecord.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_action_records_get_response import AdminActionRecordsGetResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminActionRecordsGetResponse from a JSON string
admin_action_records_get_response_instance = AdminActionRecordsGetResponse.from_json(json)
# print the JSON string representation of the object
print(AdminActionRecordsGetResponse.to_json())

# convert the object into a dict
admin_action_records_get_response_dict = admin_action_records_get_response_instance.to_dict()
# create an instance of AdminActionRecordsGetResponse from a dict
admin_action_records_get_response_from_dict = AdminActionRecordsGetResponse.from_dict(admin_action_records_get_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


