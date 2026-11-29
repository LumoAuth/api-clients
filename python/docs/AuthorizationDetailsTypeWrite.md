# AuthorizationDetailsTypeWrite

Fields of POST /admin/authorization-details-types (type and name are required there) and PATCH /admin/authorization-details-types/{typeId} (only the fields that are sent change; type cannot change).

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**type** | **str** | 1 to 128 characters of a name or URI: letters, digits and URI characters, starting with a letter or digit, no spaces. Unique in the organization. | [optional] 
**name** | **str** |  | [optional] 
**description** | **str** |  | [optional] 
**allowed_fields** | **List[str]** | null (the default) &#x3D; every common field. | [optional] 
**allowed_actions** | **List[str]** | null (the default) &#x3D; any action. | [optional] 

## Example

```python
from lumoauth_api_client.models.authorization_details_type_write import AuthorizationDetailsTypeWrite

# TODO update the JSON string below
json = "{}"
# create an instance of AuthorizationDetailsTypeWrite from a JSON string
authorization_details_type_write_instance = AuthorizationDetailsTypeWrite.from_json(json)
# print the JSON string representation of the object
print(AuthorizationDetailsTypeWrite.to_json())

# convert the object into a dict
authorization_details_type_write_dict = authorization_details_type_write_instance.to_dict()
# create an instance of AuthorizationDetailsTypeWrite from a dict
authorization_details_type_write_from_dict = AuthorizationDetailsTypeWrite.from_dict(authorization_details_type_write_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


