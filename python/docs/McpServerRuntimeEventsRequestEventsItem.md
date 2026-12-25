# McpServerRuntimeEventsRequestEventsItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**type** | **str** |  | 
**reason** | **str** | &#x60;request_refused&#x60; only. | [optional] 
**tool** | **str** |  | [optional] 
**count** | **int** | &#x60;request_refused&#x60; only. | [optional] 
**action_id** | **str** | &#x60;tool_outcome&#x60; only: the &#x60;Lumo-Action-Id&#x60; of the decision that allowed the call. | [optional] 
**outcome** | **str** | &#x60;tool_outcome&#x60; only. | [optional] 
**duration_ms** | **int** | &#x60;tool_outcome&#x60; only: how long the tool ran. | [optional] 
**error_code** | **str** | &#x60;tool_outcome&#x60; only: a short code (1 to 64 letters, digits, \&quot;_\&quot;, \&quot;.\&quot;, \&quot;:\&quot; or \&quot;-\&quot;), never a message. | [optional] 

## Example

```python
from lumoauth_api_client.models.mcp_server_runtime_events_request_events_item import McpServerRuntimeEventsRequestEventsItem

# TODO update the JSON string below
json = "{}"
# create an instance of McpServerRuntimeEventsRequestEventsItem from a JSON string
mcp_server_runtime_events_request_events_item_instance = McpServerRuntimeEventsRequestEventsItem.from_json(json)
# print the JSON string representation of the object
print(McpServerRuntimeEventsRequestEventsItem.to_json())

# convert the object into a dict
mcp_server_runtime_events_request_events_item_dict = mcp_server_runtime_events_request_events_item_instance.to_dict()
# create an instance of McpServerRuntimeEventsRequestEventsItem from a dict
mcp_server_runtime_events_request_events_item_from_dict = McpServerRuntimeEventsRequestEventsItem.from_dict(mcp_server_runtime_events_request_events_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


