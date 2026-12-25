# AdminMcpServersServerKeyCreateResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**server_id** | **str** |  | [optional] 
**kid** | **str** | Key id: the first 16 hexadecimal characters of SHA-256 over the public key. | [optional] 
**server_key** | **str** | lmsk_…: the private key, shown once. null when you registered your own public key. | [optional] 
**keys** | **List[object]** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_mcp_servers_server_key_create_response_data import AdminMcpServersServerKeyCreateResponseData

# TODO update the JSON string below
json = "{}"
# create an instance of AdminMcpServersServerKeyCreateResponseData from a JSON string
admin_mcp_servers_server_key_create_response_data_instance = AdminMcpServersServerKeyCreateResponseData.from_json(json)
# print the JSON string representation of the object
print(AdminMcpServersServerKeyCreateResponseData.to_json())

# convert the object into a dict
admin_mcp_servers_server_key_create_response_data_dict = admin_mcp_servers_server_key_create_response_data_instance.to_dict()
# create an instance of AdminMcpServersServerKeyCreateResponseData from a dict
admin_mcp_servers_server_key_create_response_data_from_dict = AdminMcpServersServerKeyCreateResponseData.from_dict(admin_mcp_servers_server_key_create_response_data_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


