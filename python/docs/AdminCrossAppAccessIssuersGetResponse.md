# AdminCrossAppAccessIssuersGetResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**CrossAppAccessIssuer**](CrossAppAccessIssuer.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_cross_app_access_issuers_get_response import AdminCrossAppAccessIssuersGetResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminCrossAppAccessIssuersGetResponse from a JSON string
admin_cross_app_access_issuers_get_response_instance = AdminCrossAppAccessIssuersGetResponse.from_json(json)
# print the JSON string representation of the object
print(AdminCrossAppAccessIssuersGetResponse.to_json())

# convert the object into a dict
admin_cross_app_access_issuers_get_response_dict = admin_cross_app_access_issuers_get_response_instance.to_dict()
# create an instance of AdminCrossAppAccessIssuersGetResponse from a dict
admin_cross_app_access_issuers_get_response_from_dict = AdminCrossAppAccessIssuersGetResponse.from_dict(admin_cross_app_access_issuers_get_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


