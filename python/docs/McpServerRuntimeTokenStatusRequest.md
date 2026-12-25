# McpServerRuntimeTokenStatusRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**token** | **str** | The access token that the caller presented to the MCP server. | 

## Example

```python
from lumoauth_api_client.models.mcp_server_runtime_token_status_request import McpServerRuntimeTokenStatusRequest

# TODO update the JSON string below
json = "{}"
# create an instance of McpServerRuntimeTokenStatusRequest from a JSON string
mcp_server_runtime_token_status_request_instance = McpServerRuntimeTokenStatusRequest.from_json(json)
# print the JSON string representation of the object
print(McpServerRuntimeTokenStatusRequest.to_json())

# convert the object into a dict
mcp_server_runtime_token_status_request_dict = mcp_server_runtime_token_status_request_instance.to_dict()
# create an instance of McpServerRuntimeTokenStatusRequest from a dict
mcp_server_runtime_token_status_request_from_dict = McpServerRuntimeTokenStatusRequest.from_dict(mcp_server_runtime_token_status_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


