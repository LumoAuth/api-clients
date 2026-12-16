# AdminCrossAppAccessPoliciesListResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**List[CrossAppAccessPolicy]**](CrossAppAccessPolicy.md) |  | [optional] 
**meta** | [**ListAuthorizationDetailsTypesResponseMeta**](ListAuthorizationDetailsTypesResponseMeta.md) |  | [optional] 
**pagination** | [**PaginationMeta**](PaginationMeta.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_cross_app_access_policies_list_response import AdminCrossAppAccessPoliciesListResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminCrossAppAccessPoliciesListResponse from a JSON string
admin_cross_app_access_policies_list_response_instance = AdminCrossAppAccessPoliciesListResponse.from_json(json)
# print the JSON string representation of the object
print(AdminCrossAppAccessPoliciesListResponse.to_json())

# convert the object into a dict
admin_cross_app_access_policies_list_response_dict = admin_cross_app_access_policies_list_response_instance.to_dict()
# create an instance of AdminCrossAppAccessPoliciesListResponse from a dict
admin_cross_app_access_policies_list_response_from_dict = AdminCrossAppAccessPoliciesListResponse.from_dict(admin_cross_app_access_policies_list_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


