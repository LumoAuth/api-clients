# AdminMcpServersUserGrantsSetResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**AdminMcpServersUserGrantsSetResponseData**](AdminMcpServersUserGrantsSetResponseData.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_mcp_servers_user_grants_set_response import AdminMcpServersUserGrantsSetResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminMcpServersUserGrantsSetResponse from a JSON string
admin_mcp_servers_user_grants_set_response_instance = AdminMcpServersUserGrantsSetResponse.from_json(json)
# print the JSON string representation of the object
print(AdminMcpServersUserGrantsSetResponse.to_json())

# convert the object into a dict
admin_mcp_servers_user_grants_set_response_dict = admin_mcp_servers_user_grants_set_response_instance.to_dict()
# create an instance of AdminMcpServersUserGrantsSetResponse from a dict
admin_mcp_servers_user_grants_set_response_from_dict = AdminMcpServersUserGrantsSetResponse.from_dict(admin_mcp_servers_user_grants_set_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


