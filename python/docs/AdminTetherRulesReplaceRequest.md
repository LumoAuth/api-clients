# AdminTetherRulesReplaceRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**version** | **int** | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. | [optional] 
**fail** | **str** | What a device does when it cannot read its rules. Not sent: no change. | [optional] 
**message** | **str** | What the coding agent is told when a rule blocks it. Not sent: no change. | [optional] 
**list** | [**List[AdminTetherRulesReplaceRequestListItem]**](AdminTetherRulesReplaceRequestListItem.md) |  | 

## Example

```python
from lumoauth_api_client.models.admin_tether_rules_replace_request import AdminTetherRulesReplaceRequest

# TODO update the JSON string below
json = "{}"
# create an instance of AdminTetherRulesReplaceRequest from a JSON string
admin_tether_rules_replace_request_instance = AdminTetherRulesReplaceRequest.from_json(json)
# print the JSON string representation of the object
print(AdminTetherRulesReplaceRequest.to_json())

# convert the object into a dict
admin_tether_rules_replace_request_dict = admin_tether_rules_replace_request_instance.to_dict()
# create an instance of AdminTetherRulesReplaceRequest from a dict
admin_tether_rules_replace_request_from_dict = AdminTetherRulesReplaceRequest.from_dict(admin_tether_rules_replace_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


