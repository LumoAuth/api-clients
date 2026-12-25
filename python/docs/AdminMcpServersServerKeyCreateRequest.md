# AdminMcpServersServerKeyCreateRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**public_key** | **str** | Optional. The base64url form of the 32 raw bytes of an Ed25519 public key that you created. LumoAuth then returns no private key. | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_mcp_servers_server_key_create_request import AdminMcpServersServerKeyCreateRequest

# TODO update the JSON string below
json = "{}"
# create an instance of AdminMcpServersServerKeyCreateRequest from a JSON string
admin_mcp_servers_server_key_create_request_instance = AdminMcpServersServerKeyCreateRequest.from_json(json)
# print the JSON string representation of the object
print(AdminMcpServersServerKeyCreateRequest.to_json())

# convert the object into a dict
admin_mcp_servers_server_key_create_request_dict = admin_mcp_servers_server_key_create_request_instance.to_dict()
# create an instance of AdminMcpServersServerKeyCreateRequest from a dict
admin_mcp_servers_server_key_create_request_from_dict = AdminMcpServersServerKeyCreateRequest.from_dict(admin_mcp_servers_server_key_create_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


