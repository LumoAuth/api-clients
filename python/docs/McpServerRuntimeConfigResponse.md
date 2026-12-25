# McpServerRuntimeConfigResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**server_id** | **str** |  | [optional] 
**status** | **str** |  | [optional] 
**resource** | **str** |  | [optional] 
**require_dpop** | **bool** |  | [optional] 
**scopes_supported** | **List[str]** |  | [optional] 
**token_lifetime** | **int** |  | [optional] 
**checks** | [**McpServerRuntimeConfigResponseChecks**](McpServerRuntimeConfigResponseChecks.md) |  | [optional] 
**tool_policy** | [**McpServerRuntimeConfigResponseToolPolicy**](McpServerRuntimeConfigResponseToolPolicy.md) |  | [optional] 
**tool_pinning** | [**McpServerRuntimeConfigResponseToolPinning**](McpServerRuntimeConfigResponseToolPinning.md) |  | [optional] 
**tools** | **List[object]** |  | [optional] 
**review_url** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.mcp_server_runtime_config_response import McpServerRuntimeConfigResponse

# TODO update the JSON string below
json = "{}"
# create an instance of McpServerRuntimeConfigResponse from a JSON string
mcp_server_runtime_config_response_instance = McpServerRuntimeConfigResponse.from_json(json)
# print the JSON string representation of the object
print(McpServerRuntimeConfigResponse.to_json())

# convert the object into a dict
mcp_server_runtime_config_response_dict = mcp_server_runtime_config_response_instance.to_dict()
# create an instance of McpServerRuntimeConfigResponse from a dict
mcp_server_runtime_config_response_from_dict = McpServerRuntimeConfigResponse.from_dict(mcp_server_runtime_config_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


