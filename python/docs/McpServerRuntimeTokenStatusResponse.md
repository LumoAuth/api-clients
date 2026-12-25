# McpServerRuntimeTokenStatusResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**active** | **bool** |  | [optional] 
**exp** | **int** | Expiry of the token (Unix time), when active. | [optional] 
**reason** | **str** | Why the token is not active. | [optional] 

## Example

```python
from lumoauth_api_client.models.mcp_server_runtime_token_status_response import McpServerRuntimeTokenStatusResponse

# TODO update the JSON string below
json = "{}"
# create an instance of McpServerRuntimeTokenStatusResponse from a JSON string
mcp_server_runtime_token_status_response_instance = McpServerRuntimeTokenStatusResponse.from_json(json)
# print the JSON string representation of the object
print(McpServerRuntimeTokenStatusResponse.to_json())

# convert the object into a dict
mcp_server_runtime_token_status_response_dict = mcp_server_runtime_token_status_response_instance.to_dict()
# create an instance of McpServerRuntimeTokenStatusResponse from a dict
mcp_server_runtime_token_status_response_from_dict = McpServerRuntimeTokenStatusResponse.from_dict(mcp_server_runtime_token_status_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


