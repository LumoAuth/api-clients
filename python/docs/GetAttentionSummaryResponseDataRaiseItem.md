# GetAttentionSummaryResponseDataRaiseItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**type** | **str** |  | [optional] 
**label** | **str** |  | [optional] 
**count** | **int** |  | [optional] 
**points** | **int** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.get_attention_summary_response_data_raise_item import GetAttentionSummaryResponseDataRaiseItem

# TODO update the JSON string below
json = "{}"
# create an instance of GetAttentionSummaryResponseDataRaiseItem from a JSON string
get_attention_summary_response_data_raise_item_instance = GetAttentionSummaryResponseDataRaiseItem.from_json(json)
# print the JSON string representation of the object
print(GetAttentionSummaryResponseDataRaiseItem.to_json())

# convert the object into a dict
get_attention_summary_response_data_raise_item_dict = get_attention_summary_response_data_raise_item_instance.to_dict()
# create an instance of GetAttentionSummaryResponseDataRaiseItem from a dict
get_attention_summary_response_data_raise_item_from_dict = GetAttentionSummaryResponseDataRaiseItem.from_dict(get_attention_summary_response_data_raise_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


