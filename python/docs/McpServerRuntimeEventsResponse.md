# McpServerRuntimeEventsResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**accepted** | **int** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.mcp_server_runtime_events_response import McpServerRuntimeEventsResponse

# TODO update the JSON string below
json = "{}"
# create an instance of McpServerRuntimeEventsResponse from a JSON string
mcp_server_runtime_events_response_instance = McpServerRuntimeEventsResponse.from_json(json)
# print the JSON string representation of the object
print(McpServerRuntimeEventsResponse.to_json())

# convert the object into a dict
mcp_server_runtime_events_response_dict = mcp_server_runtime_events_response_instance.to_dict()
# create an instance of McpServerRuntimeEventsResponse from a dict
mcp_server_runtime_events_response_from_dict = McpServerRuntimeEventsResponse.from_dict(mcp_server_runtime_events_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


