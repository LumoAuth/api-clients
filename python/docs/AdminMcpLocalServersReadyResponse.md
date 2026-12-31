# AdminMcpLocalServersReadyResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**AdminMcpLocalServersReadyResponseData**](AdminMcpLocalServersReadyResponseData.md) |  | [optional] 
**server_key** | **str** | lmsk_…: shown once. Set it as LUMOAUTH_MCP_SERVER_KEY. | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_mcp_local_servers_ready_response import AdminMcpLocalServersReadyResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminMcpLocalServersReadyResponse from a JSON string
admin_mcp_local_servers_ready_response_instance = AdminMcpLocalServersReadyResponse.from_json(json)
# print the JSON string representation of the object
print(AdminMcpLocalServersReadyResponse.to_json())

# convert the object into a dict
admin_mcp_local_servers_ready_response_dict = admin_mcp_local_servers_ready_response_instance.to_dict()
# create an instance of AdminMcpLocalServersReadyResponse from a dict
admin_mcp_local_servers_ready_response_from_dict = AdminMcpLocalServersReadyResponse.from_dict(admin_mcp_local_servers_ready_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


