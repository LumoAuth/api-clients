# AdminActionRecordsExportResponseRecordsItem


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**seq** | **int** |  | [optional] 
**jws** | **str** | The signed record (typ lumo-action-record+jws). | [optional] 
**payload** | **str** | Only for a record that still waits for its signature: the canonical JSON. | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_action_records_export_response_records_item import AdminActionRecordsExportResponseRecordsItem

# TODO update the JSON string below
json = "{}"
# create an instance of AdminActionRecordsExportResponseRecordsItem from a JSON string
admin_action_records_export_response_records_item_instance = AdminActionRecordsExportResponseRecordsItem.from_json(json)
# print the JSON string representation of the object
print(AdminActionRecordsExportResponseRecordsItem.to_json())

# convert the object into a dict
admin_action_records_export_response_records_item_dict = admin_action_records_export_response_records_item_instance.to_dict()
# create an instance of AdminActionRecordsExportResponseRecordsItem from a dict
admin_action_records_export_response_records_item_from_dict = AdminActionRecordsExportResponseRecordsItem.from_dict(admin_action_records_export_response_records_item_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


