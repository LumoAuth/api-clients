# CrossAppAccessClientWrite


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cross_app_access_enabled** | **bool** |  | [optional] 
**id_jag_redemption_enabled** | **bool** | Confidential clients only. | [optional] 

## Example

```python
from lumoauth_api_client.models.cross_app_access_client_write import CrossAppAccessClientWrite

# TODO update the JSON string below
json = "{}"
# create an instance of CrossAppAccessClientWrite from a JSON string
cross_app_access_client_write_instance = CrossAppAccessClientWrite.from_json(json)
# print the JSON string representation of the object
print(CrossAppAccessClientWrite.to_json())

# convert the object into a dict
cross_app_access_client_write_dict = cross_app_access_client_write_instance.to_dict()
# create an instance of CrossAppAccessClientWrite from a dict
cross_app_access_client_write_from_dict = CrossAppAccessClientWrite.from_dict(cross_app_access_client_write_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


