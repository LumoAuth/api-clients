# AdminTetherRulesReplaceRequestListItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **str** |  | [optional] 
**name** | **str** |  | 
**effect** | **str** | ask: the action waits until a person answers; without an answer in time it is blocked. | 
**enabled** | **bool** |  | [optional] [default to True]
**severity** | **str** | How serious a match is, for alerts. | [optional] [default to 'medium']
**mode** | **str** | Deny and Ask rules only. monitor: this rule records what it would have done. | [optional] [default to 'enforce']
**monitor_until** | **date** | Deny and Ask rules with mode monitor: the day (UTC) from which the rule enforces by itself. | [optional] 
**approver** | **Dict[str, object]** | Ask rules only: who answers. &#x60;{\&quot;type\&quot;:\&quot;admins\&quot;}&#x60; (default), &#x60;{\&quot;type\&quot;:\&quot;user\&quot;,\&quot;user_id\&quot;:\&quot;&lt;id of a user of this organization&gt;\&quot;}&#x60; or &#x60;{\&quot;type\&quot;:\&quot;self\&quot;}&#x60; (the developer confirms in the coding tool). | [optional] 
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


