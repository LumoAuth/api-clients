# AdminTetherRulesReplaceRequestListItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **str** |  | [optional] 
**name** | **str** |  | 
**effect** | **str** |  | 
**enabled** | **bool** |  | [optional] [default to True]
**match** | **Dict[str, List[str]]** | tools, capabilities, risks, commands, paths, mcp_servers, repos: lists of text. Every list that is sent must match. | 
**message** | **str** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_tether_rules_replace_request_list_item import AdminTetherRulesReplaceRequestListItem

# TODO update the JSON string below
json = "{}"
# create an instance of AdminTetherRulesReplaceRequestListItem from a JSON string
admin_tether_rules_replace_request_list_item_instance = AdminTetherRulesReplaceRequestListItem.from_json(json)
# print the JSON string representation of the object
print(AdminTetherRulesReplaceRequestListItem.to_json())

# convert the object into a dict
admin_tether_rules_replace_request_list_item_dict = admin_tether_rules_replace_request_list_item_instance.to_dict()
# create an instance of AdminTetherRulesReplaceRequestListItem from a dict
admin_tether_rules_replace_request_list_item_from_dict = AdminTetherRulesReplaceRequestListItem.from_dict(admin_tether_rules_replace_request_list_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


