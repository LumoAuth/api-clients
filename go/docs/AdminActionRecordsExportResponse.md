# AdminActionRecordsExportResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Manifest** | Pointer to **map[string]interface{}** | format, version, org, exported_at, selection, count, first_seq, last_seq, records_digest. | [optional] 
**ManifestJws** | Pointer to **string** | JWS over the canonical JSON of manifest (typ lumo-action-records-export+jws). | [optional] 
**Keys** | Pointer to **map[string]interface{}** | The organization&#39;s action record keys (a JWK Set). | [optional] 
**Records** | Pointer to [**[]AdminActionRecordsExportResponseRecordsItem**](AdminActionRecordsExportResponseRecordsItem.md) |  | [optional] 

## Methods

### NewAdminActionRecordsExportResponse

`func NewAdminActionRecordsExportResponse() *AdminActionRecordsExportResponse`

NewAdminActionRecordsExportResponse instantiates a new AdminActionRecordsExportResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminActionRecordsExportResponseWithDefaults

`func NewAdminActionRecordsExportResponseWithDefaults() *AdminActionRecordsExportResponse`

NewAdminActionRecordsExportResponseWithDefaults instantiates a new AdminActionRecordsExportResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetManifest

`func (o *AdminActionRecordsExportResponse) GetManifest() map[string]interface{}`

GetManifest returns the Manifest field if non-nil, zero value otherwise.

### GetManifestOk

`func (o *AdminActionRecordsExportResponse) GetManifestOk() (*map[string]interface{}, bool)`

GetManifestOk returns a tuple with the Manifest field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetManifest

`func (o *AdminActionRecordsExportResponse) SetManifest(v map[string]interface{})`

SetManifest sets Manifest field to given value.

### HasManifest

`func (o *AdminActionRecordsExportResponse) HasManifest() bool`

HasManifest returns a boolean if a field has been set.

### GetManifestJws

`func (o *AdminActionRecordsExportResponse) GetManifestJws() string`

GetManifestJws returns the ManifestJws field if non-nil, zero value otherwise.

### GetManifestJwsOk

`func (o *AdminActionRecordsExportResponse) GetManifestJwsOk() (*string, bool)`

GetManifestJwsOk returns a tuple with the ManifestJws field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetManifestJws

`func (o *AdminActionRecordsExportResponse) SetManifestJws(v string)`

SetManifestJws sets ManifestJws field to given value.

### HasManifestJws

`func (o *AdminActionRecordsExportResponse) HasManifestJws() bool`

HasManifestJws returns a boolean if a field has been set.

### GetKeys

`func (o *AdminActionRecordsExportResponse) GetKeys() map[string]interface{}`

GetKeys returns the Keys field if non-nil, zero value otherwise.

### GetKeysOk

`func (o *AdminActionRecordsExportResponse) GetKeysOk() (*map[string]interface{}, bool)`

GetKeysOk returns a tuple with the Keys field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetKeys

`func (o *AdminActionRecordsExportResponse) SetKeys(v map[string]interface{})`

SetKeys sets Keys field to given value.

### HasKeys

`func (o *AdminActionRecordsExportResponse) HasKeys() bool`

HasKeys returns a boolean if a field has been set.

### GetRecords

`func (o *AdminActionRecordsExportResponse) GetRecords() []AdminActionRecordsExportResponseRecordsItem`

GetRecords returns the Records field if non-nil, zero value otherwise.

### GetRecordsOk

`func (o *AdminActionRecordsExportResponse) GetRecordsOk() (*[]AdminActionRecordsExportResponseRecordsItem, bool)`

GetRecordsOk returns a tuple with the Records field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRecords

`func (o *AdminActionRecordsExportResponse) SetRecords(v []AdminActionRecordsExportResponseRecordsItem)`

SetRecords sets Records field to given value.

### HasRecords

`func (o *AdminActionRecordsExportResponse) HasRecords() bool`

HasRecords returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


