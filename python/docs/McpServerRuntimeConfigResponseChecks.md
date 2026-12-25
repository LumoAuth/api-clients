# McpServerRuntimeConfigResponseChecks


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**strict_ttl** | **int** |  | [optional] 
**relaxed_ttl** | **int** |  | [optional] 
**refresh_interval** | **int** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.mcp_server_runtime_config_response_checks import McpServerRuntimeConfigResponseChecks

# TODO update the JSON string below
json = "{}"
# create an instance of McpServerRuntimeConfigResponseChecks from a JSON string
mcp_server_runtime_config_response_checks_instance = McpServerRuntimeConfigResponseChecks.from_json(json)
# print the JSON string representation of the object
print(McpServerRuntimeConfigResponseChecks.to_json())

# convert the object into a dict
mcp_server_runtime_config_response_checks_dict = mcp_server_runtime_config_response_checks_instance.to_dict()
# create an instance of McpServerRuntimeConfigResponseChecks from a dict
mcp_server_runtime_config_response_checks_from_dict = McpServerRuntimeConfigResponseChecks.from_dict(mcp_server_runtime_config_response_checks_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


