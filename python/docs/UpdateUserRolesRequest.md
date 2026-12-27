# UpdateUserRolesRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**roles** | **List[str]** | The full list of role slugs. A slug that is no role of the organization refuses the request (400) and changes nothing. | 

## Example

```python
from lumoauth_api_client.models.update_user_roles_request import UpdateUserRolesRequest

# TODO update the JSON string below
json = "{}"
# create an instance of UpdateUserRolesRequest from a JSON string
update_user_roles_request_instance = UpdateUserRolesRequest.from_json(json)
# print the JSON string representation of the object
print(UpdateUserRolesRequest.to_json())

# convert the object into a dict
update_user_roles_request_dict = update_user_roles_request_instance.to_dict()
# create an instance of UpdateUserRolesRequest from a dict
update_user_roles_request_from_dict = UpdateUserRolesRequest.from_dict(update_user_roles_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


