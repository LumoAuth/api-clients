# CrossAppAccessClient

The Cross App Access flags of an OAuth client.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **int** |  | 
**client_id** | **str** |  | 
**name** | **str** |  | 
**cross_app_access_enabled** | **bool** | The client may obtain identity assertions (it also needs a grant policy). | 
**id_jag_redemption_enabled** | **bool** | The client may redeem identity assertions of trusted issuers. | 

## Example

```python
from lumoauth_api_client.models.cross_app_access_client import CrossAppAccessClient

# TODO update the JSON string below
json = "{}"
# create an instance of CrossAppAccessClient from a JSON string
cross_app_access_client_instance = CrossAppAccessClient.from_json(json)
# print the JSON string representation of the object
print(CrossAppAccessClient.to_json())

# convert the object into a dict
cross_app_access_client_dict = cross_app_access_client_instance.to_dict()
# create an instance of CrossAppAccessClient from a dict
cross_app_access_client_from_dict = CrossAppAccessClient.from_dict(cross_app_access_client_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


