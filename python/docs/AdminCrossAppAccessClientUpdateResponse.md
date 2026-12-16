# AdminCrossAppAccessClientUpdateResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**CrossAppAccessClient**](CrossAppAccessClient.md) |  | [optional] 
**message** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_cross_app_access_client_update_response import AdminCrossAppAccessClientUpdateResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminCrossAppAccessClientUpdateResponse from a JSON string
admin_cross_app_access_client_update_response_instance = AdminCrossAppAccessClientUpdateResponse.from_json(json)
# print the JSON string representation of the object
print(AdminCrossAppAccessClientUpdateResponse.to_json())

# convert the object into a dict
admin_cross_app_access_client_update_response_dict = admin_cross_app_access_client_update_response_instance.to_dict()
# create an instance of AdminCrossAppAccessClientUpdateResponse from a dict
admin_cross_app_access_client_update_response_from_dict = AdminCrossAppAccessClientUpdateResponse.from_dict(admin_cross_app_access_client_update_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


