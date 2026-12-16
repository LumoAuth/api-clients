# AdminCrossAppAccessClientGetResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**CrossAppAccessClient**](CrossAppAccessClient.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_cross_app_access_client_get_response import AdminCrossAppAccessClientGetResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminCrossAppAccessClientGetResponse from a JSON string
admin_cross_app_access_client_get_response_instance = AdminCrossAppAccessClientGetResponse.from_json(json)
# print the JSON string representation of the object
print(AdminCrossAppAccessClientGetResponse.to_json())

# convert the object into a dict
admin_cross_app_access_client_get_response_dict = admin_cross_app_access_client_get_response_instance.to_dict()
# create an instance of AdminCrossAppAccessClientGetResponse from a dict
admin_cross_app_access_client_get_response_from_dict = AdminCrossAppAccessClientGetResponse.from_dict(admin_cross_app_access_client_get_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


