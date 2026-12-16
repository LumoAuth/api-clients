# AdminCrossAppAccessPoliciesCreateResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**CrossAppAccessPolicy**](CrossAppAccessPolicy.md) |  | [optional] 
**message** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_cross_app_access_policies_create_response import AdminCrossAppAccessPoliciesCreateResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminCrossAppAccessPoliciesCreateResponse from a JSON string
admin_cross_app_access_policies_create_response_instance = AdminCrossAppAccessPoliciesCreateResponse.from_json(json)
# print the JSON string representation of the object
print(AdminCrossAppAccessPoliciesCreateResponse.to_json())

# convert the object into a dict
admin_cross_app_access_policies_create_response_dict = admin_cross_app_access_policies_create_response_instance.to_dict()
# create an instance of AdminCrossAppAccessPoliciesCreateResponse from a dict
admin_cross_app_access_policies_create_response_from_dict = AdminCrossAppAccessPoliciesCreateResponse.from_dict(admin_cross_app_access_policies_create_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


