# AuthorizationDetailsType

An RFC 9396 authorization details type that the organization's applications may request in a user sign-in.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **int** |  | 
**type** | **str** | The identifier that a request names in authorization_details[].type. Cannot change. | 
**name** | **str** | Shown on the consent page. | 
**description** | **str** | Shown on the consent page under the name. | 
**allowed_fields** | **List[str]** | The common fields that a request of this type may carry; null &#x3D; all of them. | 
**allowed_actions** | **List[str]** | The values that actions may hold; null &#x3D; any value. | 
**created_at** | **datetime** |  | 
**updated_at** | **datetime** |  | 

## Example

```python
from lumoauth_api_client.models.authorization_details_type import AuthorizationDetailsType

# TODO update the JSON string below
json = "{}"
# create an instance of AuthorizationDetailsType from a JSON string
authorization_details_type_instance = AuthorizationDetailsType.from_json(json)
# print the JSON string representation of the object
print(AuthorizationDetailsType.to_json())

# convert the object into a dict
authorization_details_type_dict = authorization_details_type_instance.to_dict()
# create an instance of AuthorizationDetailsType from a dict
authorization_details_type_from_dict = AuthorizationDetailsType.from_dict(authorization_details_type_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


