# CrossAppAccessIssuerWrite

Fields of POST /admin/cross-app-access/trusted-issuers (issuer is required there) and PATCH /admin/cross-app-access/trusted-issuers/{issuerId} (only the fields that are sent change). An unknown field is refused.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**issuer** | **str** | https issuer URL, as in the iss claim. Unique in the organization. | [optional] 
**jwks_uri** | **str** | https address of the provider&#39;s public keys, publicly reachable. | [optional] 
**allowed_client_id** | **str** | client_id of a confidential client of the organization. | [optional] 
**allowed_redeeming_client_ids** | **List[str]** |  | [optional] 
**enabled** | **bool** |  | [optional] [default to True]

## Example

```python
from lumoauth_api_client.models.cross_app_access_issuer_write import CrossAppAccessIssuerWrite

# TODO update the JSON string below
json = "{}"
# create an instance of CrossAppAccessIssuerWrite from a JSON string
cross_app_access_issuer_write_instance = CrossAppAccessIssuerWrite.from_json(json)
# print the JSON string representation of the object
print(CrossAppAccessIssuerWrite.to_json())

# convert the object into a dict
cross_app_access_issuer_write_dict = cross_app_access_issuer_write_instance.to_dict()
# create an instance of CrossAppAccessIssuerWrite from a dict
cross_app_access_issuer_write_from_dict = CrossAppAccessIssuerWrite.from_dict(cross_app_access_issuer_write_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


