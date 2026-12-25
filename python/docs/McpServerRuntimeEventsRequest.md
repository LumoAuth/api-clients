# McpServerRuntimeEventsRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**events** | [**List[McpServerRuntimeEventsRequestEventsItem]**](McpServerRuntimeEventsRequestEventsItem.md) |  | 

## Example

```python
from lumoauth_api_client.models.mcp_server_runtime_events_request import McpServerRuntimeEventsRequest

# TODO update the JSON string below
json = "{}"
# create an instance of McpServerRuntimeEventsRequest from a JSON string
mcp_server_runtime_events_request_instance = McpServerRuntimeEventsRequest.from_json(json)
# print the JSON string representation of the object
print(McpServerRuntimeEventsRequest.to_json())

# convert the object into a dict
mcp_server_runtime_events_request_dict = mcp_server_runtime_events_request_instance.to_dict()
# create an instance of McpServerRuntimeEventsRequest from a dict
mcp_server_runtime_events_request_from_dict = McpServerRuntimeEventsRequest.from_dict(mcp_server_runtime_events_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


