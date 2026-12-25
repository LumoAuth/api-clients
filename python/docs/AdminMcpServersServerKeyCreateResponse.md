# AdminMcpServersServerKeyCreateResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**AdminMcpServersServerKeyCreateResponseData**](AdminMcpServersServerKeyCreateResponseData.md) |  | [optional] 
**message** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_mcp_servers_server_key_create_response import AdminMcpServersServerKeyCreateResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminMcpServersServerKeyCreateResponse from a JSON string
admin_mcp_servers_server_key_create_response_instance = AdminMcpServersServerKeyCreateResponse.from_json(json)
# print the JSON string representation of the object
print(AdminMcpServersServerKeyCreateResponse.to_json())

# convert the object into a dict
admin_mcp_servers_server_key_create_response_dict = admin_mcp_servers_server_key_create_response_instance.to_dict()
# create an instance of AdminMcpServersServerKeyCreateResponse from a dict
admin_mcp_servers_server_key_create_response_from_dict = AdminMcpServersServerKeyCreateResponse.from_dict(admin_mcp_servers_server_key_create_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


