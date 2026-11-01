// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! Helper functions for reading FITS files.

pub(crate) mod error;
use crate::fitsio::{
    hdu::*,
    tables::{ConcreteColumnDescription, ReadsCol},
    FitsFile,
};
pub use error::FitsError;
use log::error;
use log::trace;
#[cfg(not(feature = "fitsio-pure"))]
use std::ffi::*;
#[cfg(not(feature = "fitsio-pure"))]
use std::ptr;

#[cfg(test)]
mod test;

/// Open a fits file.
///
/// # Examples
///
/// ```
/// # use mwalib::*;
/// # fn main() -> Result<(), FitsError> {
/// let metafits = "test_files/1101503312_1_timestep/1101503312.metafits";
/// let mut fptr = fits_open!(&metafits)?;
/// #     Ok(())
/// # }
/// ```
#[macro_export]
macro_rules! fits_open {
    ($fptr:expr) => {
        $crate::_open_fits($fptr, file!(), line!())
    };
}

/// Open a fits file's HDU by index.
///
/// # Examples
///
/// ```
/// # use mwalib::*;
/// # fn main() -> Result<(), FitsError> {
/// // Open a fits file
/// let metafits = "test_files/1101503312_1_timestep/1101503312.metafits";
/// let mut fptr = fits_open!(&metafits)?;
/// // Open HDU 1 (index 0).
/// let hdu = fits_open_hdu!(&mut fptr, 0)?;
/// #     Ok(())
/// # }
/// ```
#[macro_export]
macro_rules! fits_open_hdu {
    ($fptr:expr, $hdu_num:expr) => {
        $crate::_open_hdu($fptr, $hdu_num, file!(), line!())
    };
}

/// Open a fits file's HDU by name.
///
/// # Examples
///
/// ```
/// # use mwalib::*;
/// # fn main() -> Result<(), FitsError> {
/// // Open a fits file
/// let metafits = "test_files/1101503312_1_timestep/1101503312.metafits";
/// let mut fptr = fits_open!(&metafits)?;
/// // Open the HDU called "TILEDATA".
/// let hdu = fits_open_hdu_by_name!(&mut fptr, "TILEDATA")?;
/// #     Ok(())
/// # }
/// ```
#[macro_export]
macro_rules! fits_open_hdu_by_name {
    ($fptr:expr, $hdu_name:expr) => {
        $crate::_open_hdu_by_name($fptr, $hdu_name, file!(), line!())
    };
}

/// Given a FITS file pointer, a HDU that belongs to it, and a keyword, pull out
/// the value of the keyword, parsing it into the desired type.
///
/// # Arguments
///
/// * `fits_fptr` - A reference to the `FITSFile` object.
///
/// * `hdu` - A reference to the HDU you want to find `keyword` in the header of.
///
/// * `keyword` - String containing the keyword to read.
///
///
/// # Returns
///
/// *  A Result containing the value read or an error.
///
/// # Examples
///
/// ```
/// # use mwalib::*;
/// # fn main() -> Result<(), FitsError> {
/// let metafits = "test_files/1101503312_1_timestep/1101503312.metafits";
/// let mut fptr = fits_open!(&metafits)?;
/// let hdu = fits_open_hdu!(&mut fptr, 0)?;
/// let freq_centre: f64 = get_required_fits_key!(&mut fptr, &hdu, "FREQCENT")?;
/// assert_eq!(freq_centre, 154.24);
/// #     Ok(())
/// # }
/// ```
#[macro_export]
macro_rules! get_required_fits_key {
    ($fptr:expr, $hdu:expr, $keyword:expr) => {
        _get_required_fits_key($fptr, $hdu, $keyword, file!(), line!())
    };
}

/// Get a column of values from a fits file's table HDU.
///
/// # Examples
///
/// ```
/// # use mwalib::*;
/// # fn main() -> Result<(), FitsError> {
/// let metafits = "test_files/1101503312_1_timestep/1101503312.metafits";
/// let mut fptr = fits_open!(&metafits)?;
/// let hdu = fits_open_hdu!(&mut fptr, 1)?;
/// let east: Vec<f32> = get_fits_col!(&mut fptr, &hdu, "East")?;
/// assert_eq!(east[0], -585.675);
/// #     Ok(())
/// # }
/// ```
#[macro_export]
macro_rules! get_fits_col {
    ($fptr:expr, $hdu:expr, $keyword:expr) => {
        _get_fits_col($fptr, $hdu, $keyword, file!(), line!())
    };
}

/// Get the size of the image on the supplied FITS file pointer and HDU.
///
/// # Arguments
///
/// * `fits_fptr` - A reference to the `FITSFile` object.
///
/// * `hdu` - A reference to the HDU you want to find the image dimensions of.
///
///
/// # Returns
///
/// *  A Result containing a vector of the size of each dimension, if Ok.
///
#[macro_export]
macro_rules! get_hdu_image_size {
    ($fptr:expr, $hdu:expr) => {
        _get_hdu_image_size($fptr, $hdu, file!(), line!())
    };
}

/// Given a FITS file pointer, and a keyword to a long string keyword that may
/// or may not exist, pull out the long string of the keyword. This deals with
/// FITSs CONTINUE mechanism by calling a low level fits function.
///
/// # Arguments
///
/// * `fits_fptr` - A reference to the `FITSFile` object.
///
/// * `hdu` - A reference to the HDU you want to find `keyword` in the header of.
///
/// * `keyword` - String containing the keyword to read.
///
///
/// # Returns
///
/// * A Result containing an Option containing the value read or None if the key did not exist, or an error.
///
#[macro_export]
macro_rules! get_optional_fits_key_long_string {
    ($fptr:expr, $hdu:expr, $keyword:expr) => {
        _get_optional_fits_key_long_string($fptr, $hdu, $keyword, file!(), line!())
    };
}

/// Given a FITS file pointer, and a keyword to a long string keyword, pull out
/// the long string of the keyword. This deals with FITSs CONTINUE mechanism by
/// calling a low level fits function.
///
/// # Arguments
///
/// * `fits_fptr` - A reference to the `FITSFile` object.
///
/// * `hdu` - A reference to the HDU you want to find `keyword` in the header of.
///
/// * `keyword` - String containing the keyword to read.
///
///
/// # Returns
///
/// * A Result containing the value read or an error.
///
#[macro_export]
macro_rules! get_required_fits_key_long_string {
    ($fptr:expr, $hdu:expr, $keyword:expr) => {
        _get_required_fits_key_long_string($fptr, $hdu, $keyword, file!(), line!())
    };
}

/// Given a FITS file pointer and a HDU, read the associated image.
///
/// # Arguments
///
/// * `fits_fptr` - A reference to the `FITSFile` object.
///
/// * `hdu` - A reference to the HDU you want to find `keyword` in the header of.
///
///
/// # Returns
///
/// * A Result containing the vector of data or an error.
///
#[macro_export]
macro_rules! get_fits_image {
    ($fptr:expr, $hdu:expr) => {
        _get_fits_image($fptr, $hdu, file!(), line!())
    };
}

/// Given a FITS file pointer and a HDU, read the associated float image.
///
/// # Arguments
///
/// * `fits_fptr` - A reference to the `FITSFile` object.
///
/// * `hdu` - A reference to the HDU you want to find `keyword` in the header of.
///
/// * `buffer` - Buffer of floats (as a slice) to fill with data from the HDU.
///
///
/// # Returns
///
/// * A Result of Ok on success, Err on error.
///
#[macro_export]
macro_rules! get_fits_float_image_into_buffer {
    ($fptr:expr, $hdu:expr, $buffer:expr) => {
        _get_fits_float_img_into_buf($fptr, $hdu, $buffer, file!(), line!())
    };
}

/// Open a fits file.
///
/// To only be used internally; use the `fits_open!` macro instead.
#[doc(hidden)]
pub fn _open_fits<T: AsRef<std::path::Path>>(
    file: T,
    source_file: &'static str,
    source_line: u32,
) -> Result<FitsFile, FitsError> {
    match FitsFile::open(&file) {
        Ok(f) => {
            trace!("_open_fits() filename: '{}'", file.as_ref().display());
            Ok(f)
        }
        Err(e) => Err(FitsError::Open {
            fits_error: e,
            fits_filename: file.as_ref().to_path_buf(),
            source_file,
            source_line,
        }),
    }
}

/// Open a fits file's HDU by index.
///
/// To only be used internally; use the `fits_open_hdu!` macro instead.
#[doc(hidden)]
pub fn _open_hdu(
    fits_fptr: &mut FitsFile,
    hdu_num: usize,
    source_file: &'static str,
    source_line: u32,
) -> Result<FitsHdu, FitsError> {
    match fits_fptr.hdu(hdu_num) {
        Ok(f) => {
            trace!(
                "_open_hdu() filename: '{}' hdu: {}",
                fits_fptr.file_path().display(),
                hdu_num
            );
            Ok(f)
        }
        Err(e) => Err(FitsError::Fitsio {
            fits_error: e,
            fits_filename: fits_fptr.file_path().to_path_buf(),
            hdu: format!("{}", hdu_num + 1),
            source_file,
            source_line,
        }),
    }
}

/// Open a fits file's HDU by name.
///
/// To only be used internally; use the `fits_open_hdu_by_name!` macro instead.
#[doc(hidden)]
pub fn _open_hdu_by_name(
    fits_fptr: &mut FitsFile,
    hdu_name: &'static str,
    source_file: &'static str,
    source_line: u32,
) -> Result<FitsHdu, FitsError> {
    match fits_fptr.hdu(hdu_name) {
        Ok(f) => {
            trace!(
                "_open_hdu_by_name() filename: '{}' hdu: {}",
                fits_fptr.file_path().display(),
                hdu_name
            );
            Ok(f)
        }
        Err(e) => Err(FitsError::Fitsio {
            fits_error: e,
            fits_filename: fits_fptr.file_path().to_path_buf(),
            hdu: hdu_name.to_string(),
            source_file,
            source_line,
        }),
    }
}

/// Get an optional key from a fits file's HDU.
///
/// To only be used internally; use the `get_optional_fits_key!` macro instead.
// Benchmarks show that, for pulling out an i64, this function is *slightly*
// slower than just using the hdu with `read_key::<i64>` (by ~100ns on my Ryzen
// 9 3900X). But, even for small FITS values (e.g. BITPIX = -32), using an i32
// gives the wrong result (consistent with cfitsio in C), forcing the use of
// i64 for even these kinds of values. Thus, this function is nice because is
// lets rust parse the string it extracts.
//
#[doc(hidden)]
pub fn _get_optional_fits_key<T: std::str::FromStr>(
    fits_fptr: &mut FitsFile,
    hdu: &FitsHdu,
    keyword: &str,
    source_file: &'static str,
    source_line: u32,
) -> Result<Option<T>, FitsError> {
    let unparsed_value: String = match hdu.read_key(fits_fptr, keyword) {
        Ok(key_value) => key_value,
        Err(e) => match &e {
            crate::fitsio::errors::Error::Fits(fe) => match fe.status {
                202 | 204 => return Ok(None),
                _ => {
                    return Err(FitsError::Fitsio {
                        fits_error: e,
                        fits_filename: fits_fptr.file_path().to_path_buf(),
                        hdu: format!("{}", hdu.number + 1),
                        source_file,
                        source_line,
                    })
                }
            },
            _ => {
                return Err(FitsError::Fitsio {
                    fits_error: e,
                    fits_filename: fits_fptr.file_path().to_path_buf(),
                    hdu: format!("{}", hdu.number + 1),
                    source_file,
                    source_line,
                })
            }
        },
    };

    trace!(
        "_get_optional_fits_key() filename: '{}' hdu: {} keyword: '{}' value: '{}'",
        fits_fptr.file_path().display(),
        hdu.number,
        String::from(keyword),
        unparsed_value
    );

    match unparsed_value.parse() {
        Ok(parsed_value) => Ok(Some(parsed_value)),
        Err(_) => Err(FitsError::Parse {
            key: keyword.to_string(),
            fits_filename: fits_fptr.file_path().to_path_buf(),
            hdu_num: hdu.number + 1,
            source_file,
            source_line,
        }),
    }
}

/// Get a required key from a fits file's HDU.
///
/// To only be used internally; use the `get_required_fits_key!` macro instead.
#[doc(hidden)]
pub fn _get_required_fits_key<T: std::str::FromStr>(
    fits_fptr: &mut FitsFile,
    hdu: &FitsHdu,
    keyword: &str,
    source_file: &'static str,
    source_line: u32,
) -> Result<T, FitsError> {
    match _get_optional_fits_key(fits_fptr, hdu, keyword, source_file, source_line) {
        Ok(Some(value)) => Ok(value),
        Ok(None) => Err(FitsError::MissingKey {
            key: keyword.to_string(),
            fits_filename: fits_fptr.file_path().to_path_buf(),
            hdu_num: hdu.number + 1,
            source_file,
            source_line,
        }),
        Err(error) => Err(error),
    }
}

/// Get a column from a fits file's HDU.
///
/// To only be used internally; use the `fits_get_col!` macro instead.
#[doc(hidden)]
pub fn _get_fits_col<T: crate::fitsio::tables::ReadsCol>(
    fits_fptr: &mut FitsFile,
    hdu: &FitsHdu,
    keyword: &str,
    source_file: &'static str,
    source_line: u32,
) -> Result<Vec<T>, FitsError> {
    match hdu.read_col(fits_fptr, keyword) {
        Ok(c) => {
            trace!(
                "_get_fits_col() filename: '{}' hdu: {} keyword: '{}' values: {}",
                fits_fptr.file_path().display(),
                hdu.number,
                keyword,
                c.len()
            );
            Ok(c)
        }
        Err(fits_error) => Err(FitsError::Fitsio {
            fits_error,
            fits_filename: fits_fptr.file_path().to_path_buf(),
            hdu: format!("{}", hdu.number + 1),
            source_file,
            source_line,
        }),
    }
}

/// Get an optional long string out of a FITS file.
///
/// The HDU is actually not needed in this function. We supply it to this
/// function *only* because it forces the caller to open the intended HDU first,
/// so that when cfitsio is called directly, it tries to get the string from the
/// right place.
///
/// To only be used internally; use the `get_optional_fits_key_long_string!`
/// macro instead. This function exists because the rust library `fitsio` does
/// not support reading in long strings (i.e. those that have CONTINUE
/// statements).
///
/// # Safety
///
/// This function calls cfitsio. Anything goes!
#[doc(hidden)]
pub fn _get_optional_fits_key_long_string(
    fits_fptr: &mut FitsFile,
    hdu: &FitsHdu,
    keyword: &str,
    source_file: &'static str,
    source_line: u32,
) -> Result<Option<String>, FitsError> {
    // Read the long string.
    #[cfg(not(feature = "fitsio-pure"))]
    let keyword_ffi = CString::new(keyword)
        .expect("_get_optional_fits_key_long_string: CString::new() failed for keyword");
    #[cfg(not(feature = "fitsio-pure"))]
    let long_string = unsafe {
        let mut status = 0;
        let mut long_string_ptr = ptr::null_mut();
        fitsio_sys::ffgkls(
            fits_fptr.as_raw(),
            keyword_ffi.as_ptr(),
            &mut long_string_ptr,
            ptr::null_mut(),
            &mut status,
        );
        // Check the call worked!
        match status {
            0 => {
                let long_string = CString::from_raw(long_string_ptr)
                    .into_string()
                    .expect("_get_optional_fits_key_long_string: converting string_ptr failed");
                Some(long_string)
            }
            202 | 204 => None,
            _ => {
                return Err(FitsError::LongString {
                    key: keyword.to_string(),
                    fits_filename: fits_fptr.file_path().to_path_buf(),
                    hdu_num: hdu.number + 1,
                    source_file,
                    source_line,
                })
            }
        }
    };
    // read_key_longstr follows CONTINUE cards, as ffgkls does.
    #[cfg(feature = "fitsio-pure")]
    let long_string = match hdu.read_key_longstr::<String>(fits_fptr, keyword) {
        Ok(long_string) => Some(long_string),
        Err(crate::fitsio::errors::Error::Fits(e)) if e.status == 202 || e.status == 204 => None,
        Err(_) => {
            return Err(FitsError::LongString {
                key: keyword.to_string(),
                fits_filename: fits_fptr.file_path().to_path_buf(),
                hdu_num: hdu.number + 1,
                source_file,
                source_line,
            })
        }
    };

    trace!(
        "_get_optional_fits_key_long_string() filename: {} keyword: '{}' value: '{:?}'",
        fits_fptr.file_path().display(),
        keyword,
        long_string
    );
    Ok(long_string)
}

/// Get a required long string out of a FITS file.
///
/// The HDU is actually not needed in this function. We supply it to this
/// function *only* because it forces the caller to open the intended HDU first,
/// so that when cfitsio is called directly, it tries to get the string from the
/// right place.
///
/// To only be used internally; use the `get_required_fits_key_long_string!`
/// macro instead.
#[doc(hidden)]
pub fn _get_required_fits_key_long_string(
    fits_fptr: &mut FitsFile,
    hdu: &FitsHdu,
    keyword: &str,
    source_file: &'static str,
    source_line: u32,
) -> Result<String, FitsError> {
    match _get_optional_fits_key_long_string(fits_fptr, hdu, keyword, source_file, source_line) {
        Ok(Some(value)) => Ok(value),
        Ok(None) => Err(FitsError::MissingKey {
            key: keyword.to_string(),
            fits_filename: fits_fptr.file_path().to_path_buf(),
            hdu_num: hdu.number + 1,
            source_file,
            source_line,
        }),
        Err(error) => Err(error),
    }
}

/// Get the size of an image from the supplied HDU.
///
/// To only be used internally; use the `get_hdu_image_size!` macro instead.
#[doc(hidden)]
pub fn _get_hdu_image_size(
    fits_fptr: &mut FitsFile,
    hdu: &FitsHdu,
    source_file: &'static str,
    source_line: u32,
) -> Result<Vec<usize>, FitsError> {
    match &hdu.info {
        HduInfo::ImageInfo { shape, .. } => {
            trace!(
                "_get_hdu_image_size() filename: '{}' hdu: {} shape: {:?}",
                fits_fptr.file_path().display(),
                hdu.number,
                shape
            );
            Ok(shape.clone())
        }
        _ => Err(FitsError::NotImage {
            fits_filename: fits_fptr.file_path().to_path_buf(),
            hdu_num: hdu.number + 1,
            source_file,
            source_line,
        }),
    }
}

/// Get the data out of a HDU's image.
///
/// To only be used internally; use the `get_fits_image!` macro instead.
#[doc(hidden)]
pub fn _get_fits_image<T: crate::fitsio::images::ReadImage>(
    fits_fptr: &mut FitsFile,
    hdu: &FitsHdu,
    source_file: &'static str,
    source_line: u32,
) -> Result<T, FitsError> {
    match &hdu.info {
        HduInfo::ImageInfo { .. } => match hdu.read_image(fits_fptr) {
            Ok(img) => {
                trace!(
                    "_get_fits_image() filename: '{}' hdu: {}",
                    fits_fptr.file_path().display(),
                    hdu.number
                );
                Ok(img)
            }
            Err(e) => Err(FitsError::Fitsio {
                fits_error: e,
                fits_filename: fits_fptr.file_path().to_path_buf(),
                hdu: format!("{}", hdu.number + 1),
                source_file,
                source_line,
            }),
        },
        _ => Err(FitsError::NotImage {
            fits_filename: fits_fptr.file_path().to_path_buf(),
            hdu_num: hdu.number + 1,
            source_file,
            source_line,
        }),
    }
}

/// Direct read of FITS HDU
#[doc(hidden)]
pub fn _get_fits_float_img_into_buf(
    fits_fptr: &mut FitsFile,
    hdu: &FitsHdu,
    buffer: &mut [f32],
    source_file: &'static str,
    source_line: u32,
) -> Result<(), FitsError> {
    #[cfg(feature = "fitsio-pure")]
    {
        use crate::fitsio::images::ReadImageIntoBuffer;

        // Like ffgpv: the first `buffer.len()` pixels, BSCALE/BZERO applied.
        if let Err(e) = f32::read_image_into_buffer(fits_fptr, hdu, buffer) {
            return Err(FitsError::Fitsio {
                fits_error: e,
                fits_filename: fits_fptr.file_path().to_path_buf(),
                hdu: format!("{}", hdu.number + 1),
                source_file,
                source_line,
            });
        }
    }

    #[cfg(not(feature = "fitsio-pure"))]
    unsafe {
        // Get raw ptr and length to user supplied buffer
        let buffer_len = buffer.len() as i64;
        let buffer_ptr = buffer.as_mut_ptr();

        // `ffgpv` reads from cfitsio's current HDU, which any other call on this file can move. So move to `hdu`
        // here, instead of depending on the caller having just opened it. (cfitsio numbers HDUs from 1.)
        let mut status = 0;
        fitsio_sys::ffmahd(
            fits_fptr.as_raw(),
            (hdu.number + 1) as _,
            ptr::null_mut(),
            &mut status,
        );

        // Call the underlying cfitsio read function for floats
        fitsio_sys::ffgpv(
            fits_fptr.as_raw(),
            fitsio_sys::TFLOAT as _,
            1,
            buffer_len,
            ptr::null_mut(),
            buffer_ptr as *mut _,
            ptr::null_mut(),
            &mut status,
        );

        // Check fits call status
        match crate::fitsio::errors::check_status(status) {
            Ok(_) => {}
            Err(e) => {
                return Err(FitsError::Fitsio {
                    fits_error: e,
                    fits_filename: fits_fptr.file_path().to_path_buf(),
                    hdu: format!("{}", hdu.number + 1),
                    source_file,
                    source_line,
                });
            }
        }
    }

    trace!(
        "_get_fits_float_img_into_buf() filename: '{}' hdu: {}",
        fits_fptr.file_path().display(),
        hdu.number
    );

    Ok(())
}

/// Given a FITS file pointer, and a HDU pointer, read an optonal value from table in row/col.
/// NOTE: for String types, this will return Some("") if the string is empty.
///
/// # Arguments
///
/// * `fits_fptr` - A reference to the `FITSFile` object.
///
/// * `fits_tile_table_hdu` - A reference to the table HDU you want to find `col_name` in.
///
/// * `col_name` - String containing the keyword to read.
///
/// * `row` - Row number in the table.
///
///
/// # Returns
///
/// * A Result containing an option containing the value read, or None if not found or an error.
///
pub fn read_optional_cell_value<T: crate::fitsio::tables::ReadsCol>(
    fits_fptr: &mut FitsFile,
    fits_tile_table_hdu: &crate::fitsio::hdu::FitsHdu,
    col_name: &str,
    row: usize,
) -> Result<Option<T>, FitsError> {
    match fits_tile_table_hdu.read_cell_value(fits_fptr, col_name, row) {
        Ok(c) => {
            trace!(
                "read_cell_value() filename: '{}' hdu: {} col_name: '{}' row '{}'",
                fits_fptr.file_path().display(),
                fits_tile_table_hdu.number,
                col_name,
                row
            );

            // Check for empty string case for String types
            Ok(Some(c))
        }
        Err(e) => match e {
            // When the cell is null, return None.
            crate::fitsio::errors::Error::Null(_) => Ok(None),
            // Otherwise, return the error.
            _ => Err(FitsError::ReadCell {
                fits_filename: fits_fptr.file_path().to_path_buf(),
                hdu_num: fits_tile_table_hdu.number + 1,
                row_num: row,
                col_name: col_name.to_string(),
            }),
        },
    }
}

/// Given a FITS file pointer, and a HDU pointer, read an optonal String value from table in row/col.
/// NOTE: An empty string will be returned as None.
///
/// # Arguments
///
/// * `fits_fptr` - A reference to the `FITSFile` object.
///
/// * `fits_tile_table_hdu` - A reference to the table HDU you want to find `col_name` in.
///
/// * `col_name` - String containing the keyword to read.
///
/// * `row` - Row number in the table.
///
///
/// # Returns
///
/// * A Result containing an option containing the value read, or None if not found, empty string or an error.
///
pub fn read_optional_cell_string_value(
    fits_fptr: &mut FitsFile,
    fits_tile_table_hdu: &crate::fitsio::hdu::FitsHdu,
    col_name: &str,
    row: usize,
) -> Result<Option<String>, FitsError> {
    match fits_tile_table_hdu.read_cell_value::<String>(fits_fptr, col_name, row) {
        Ok(c) => {
            trace!(
                "read_cell_value() filename: '{}' hdu: {} col_name: '{}' row '{}'",
                fits_fptr.file_path().display(),
                fits_tile_table_hdu.number,
                col_name,
                row
            );

            // Check for empty string case for String types
            if c.is_empty() {
                Ok(None)
            } else {
                Ok(Some(c))
            }
        }
        Err(e) => match e {
            // When the cell is null, return None.
            crate::fitsio::errors::Error::Null(_) => Ok(None),
            // Otherwise, return the error.
            _ => Err(FitsError::ReadCell {
                fits_filename: fits_fptr.file_path().to_path_buf(),
                hdu_num: fits_tile_table_hdu.number + 1,
                row_num: row,
                col_name: col_name.to_string(),
            }),
        },
    }
}

/// Given a FITS file pointer, and a HDU pointer, read a u32 vector value from table in row/col.
///
/// # Arguments
///
/// * `fits_fptr` - A reference to the `FITSFile` object.
///
/// * `fits_tile_table_hdu` - A reference to the table HDU you want to find `col_name` in.
///
/// * `col_name` - String containing the keyword to read.
///
/// * `row` - Row number in the table.
///
/// * `n_elem` - Number of elements to read.
///
///
/// # Returns
///
/// * A Result containing an vector read, or an error.
///
pub fn read_cell_array_u32(
    fits_fptr: &mut FitsFile,
    fits_table_hdu: &FitsHdu,
    col_name: &str,
    row: usize,
    n_elem: usize,
) -> Result<Vec<u32>, FitsError> {
    read_cell_array_i32_as_u32(
        fits_fptr,
        fits_table_hdu,
        col_name,
        row,
        n_elem,
        "read_cell_array_u32",
    )
}

/// The values are read as `i32` (cfitsio's `TINT`) and reinterpreted as
/// `u32`, as reading them with `ffgcv` into a `u32` buffer did.
fn read_cell_array_i32_as_u32(
    fits_fptr: &mut FitsFile,
    fits_table_hdu: &FitsHdu,
    col_name: &str,
    row: usize,
    n_elem: usize,
    caller: &str,
) -> Result<Vec<u32>, FitsError> {
    read_cell_array::<i32>(fits_fptr, fits_table_hdu, col_name, row, n_elem, caller)
        .map(|values| values.into_iter().map(|v| v as u32).collect())
}

/// Given a FITS file pointer, and a HDU pointer, read an optional u32 vector value from table in row/col.
///
/// # Arguments
///
/// * `fits_fptr` - A reference to the `FITSFile` object.
///
/// * `fits_tile_table_hdu` - A reference to the table HDU you want to find `col_name` in.
///
/// * `col_name` - String containing the keyword to read.
///
/// * `row` - Row number in the table.
///
/// * `n_elem` - Number of elements to read.
///
///
/// # Returns
///
/// * A Result containing an option of vector read, None if not found or an error.
///
pub fn read_optional_cell_array_u32(
    fits_fptr: &mut FitsFile,
    fits_table_hdu: &FitsHdu,
    col_name: &str,
    row: usize,
    n_elem: usize,
) -> Result<Option<Vec<u32>>, FitsError> {
    read_cell_array_i32_as_u32(
        fits_fptr,
        fits_table_hdu,
        col_name,
        row,
        n_elem,
        "read_optional_cell_array_u32",
    )
    .map(Some)
}

/// Given a FITS file pointer, and a HDU pointer, read an f32 vector value from table in row/col.
///
/// # Arguments
///
/// * `fits_fptr` - A reference to the `FITSFile` object.
///
/// * `fits_tile_table_hdu` - A reference to the table HDU you want to find `col_name` in.
///
/// * `col_name` - String containing the keyword to read.
///
/// * `row` - Row number in the table.
///
/// * `n_elem` - Number of elements to read.
///
///
/// # Returns
///
/// * A Result containing the vector read, or an error.
///
/// Pull out the array-in-a-cell values. This function assumes that the output
/// datatype is f32, and that the fits datatype is E (f32), so it is not to be used
/// generally!
pub fn read_cell_array_f32(
    fits_fptr: &mut FitsFile,
    fits_table_hdu: &FitsHdu,
    col_name: &str,
    row: usize,
    n_elem: usize,
) -> Result<Vec<f32>, FitsError> {
    read_cell_array(
        fits_fptr,
        fits_table_hdu,
        col_name,
        row,
        n_elem,
        "read_cell_array_f32",
    )
}

/// Given a FITS file pointer, and a HDU pointer, read a f64 vector value from table in row/col.
///
/// # Arguments
///
/// * `fits_fptr` - A reference to the `FITSFile` object.
///
/// * `fits_tile_table_hdu` - A reference to the table HDU you want to find `col_name` in.
///
/// * `col_name` - String containing the keyword to read.
///
/// * `row` - Row number in the table.
///
/// * `n_elem` - Number of elements to read.
///
///
/// # Returns
///
/// * A Result containing a vector read, or an error.
///
pub fn read_cell_array_f64(
    fits_fptr: &mut FitsFile,
    fits_table_hdu: &FitsHdu,
    col_name: &str,
    row: usize,
    n_elem: usize,
) -> Result<Vec<f64>, FitsError> {
    read_cell_array(
        fits_fptr,
        fits_table_hdu,
        col_name,
        row,
        n_elem,
        "read_cell_array_f64",
    )
}

/// Read `n_elem` values of column `col_name` from row `row` on, as cfitsio's
/// `ffgcv` reads them: a read longer than a row runs on into the next rows.
fn read_cell_array<T: ReadsCol>(
    fits_fptr: &mut FitsFile,
    fits_table_hdu: &FitsHdu,
    col_name: &str,
    row: usize,
    n_elem: usize,
    caller: &str,
) -> Result<Vec<T>, FitsError> {
    let (_, col_desc) = find_table_col(fits_fptr, fits_table_hdu, col_name)?;
    let num_rows = n_elem.div_ceil(col_desc.data_type.repeat.max(1)).max(1);
    match fits_table_hdu.read_col_range::<T>(fits_fptr, &col_desc.name, &(row..row + num_rows)) {
        Ok(mut values) if values.len() >= n_elem => {
            values.truncate(n_elem);
            trace!(
                "{}() filename: '{}' hdu: {} col_name: '{}' row '{}'",
                caller,
                fits_fptr.file_path().display(),
                fits_table_hdu.number,
                col_name,
                row
            );
            Ok(values)
        }
        result => {
            error!(
                "ERROR {} {}() filename: '{}' hdu: {} col_name: '{}' row '{}'",
                match result {
                    Ok(values) => format!("only {} values", values.len()),
                    Err(e) => e.to_string(),
                },
                caller,
                fits_fptr.file_path().display(),
                fits_table_hdu.number,
                col_name,
                row
            );

            Err(FitsError::CellArray {
                fits_filename: fits_fptr.file_path().to_path_buf(),
                hdu_num: fits_table_hdu.number + 1,
                row_num: row,
                col_name: col_name.to_string(),
            })
        }
    }
}

/// Returns True if CFITSIO was compiled with the REENTRANT directive
///
/// # Returns
///
/// * boolean value indicating if CFITSIO is compiled with the REENTRANT directive.
///   With the "fitsio-pure" feature this is always true: fitsio-pure files
///   can be used from any thread.
///
pub fn is_fitsio_reentrant() -> bool {
    #[cfg(feature = "fitsio-pure")]
    return true;
    #[cfg(not(feature = "fitsio-pure"))]
    unsafe {
        fitsio_sys::fits_is_reentrant() == 1
    }
}

/// Given a FITS file pointer, and a HDU pointer, read value from table in row/col.
///
/// # Arguments
///
/// * `fits_fptr` - A reference to the `FITSFile` object.
///
/// * `fits_tile_table_hdu` - A reference to the table HDU you want to find `col_name` in.
///
/// * `col_name` - String containing the keyword to read.
///
/// * `row` - Row number in the table.
///
///
/// # Returns
///
/// * A Result containing the value read, or an error.
///
pub fn read_cell_value<T: crate::fitsio::tables::ReadsCol>(
    fits_fptr: &mut FitsFile,
    fits_tile_table_hdu: &crate::fitsio::hdu::FitsHdu,
    col_name: &str,
    row: usize,
) -> Result<T, FitsError> {
    match fits_tile_table_hdu.read_cell_value(fits_fptr, col_name, row) {
        Ok(c) => {
            trace!(
                "read_cell_value() filename: '{}' hdu: {} col_name: '{}' row '{}'",
                fits_fptr.file_path().display(),
                fits_tile_table_hdu.number,
                col_name,
                row
            );
            Ok(c)
        }
        Err(_) => Err(FitsError::ReadCell {
            fits_filename: fits_fptr.file_path().to_path_buf(),
            hdu_num: fits_tile_table_hdu.number + 1,
            row_num: row,
            col_name: col_name.to_string(),
        }),
    }
}

/// Given a FITS file pointer, and a HDU pointer, read a string value from table in row/col.
///
/// # Arguments
///
/// * `fits_fptr` - A reference to the `FITSFile` object.
///
/// * `fits_tile_table_hdu` - A reference to the table HDU you want to find `col_name` in.
///
/// * `col_name` - String containing the keyword to read.
///
/// * `row` - Row number in the table.
///
///
/// # Returns
///
/// * A Result containing the string read, or an error.
///
pub fn read_cell_string(
    fits_fptr: &mut FitsFile,
    fits_table_hdu: &FitsHdu,
    col_name: &str,
    row: usize,
) -> Result<String, FitsError> {
    let (_, col_desc) = find_table_col(fits_fptr, fits_table_hdu, col_name)?;

    match fits_table_hdu.read_cell_value::<String>(fits_fptr, &col_desc.name, row) {
        Ok(value) => {
            trace!(
                "read_cell_string() filename: '{}' hdu: {} col_name: '{}' row '{}'",
                fits_fptr.file_path().display(),
                fits_table_hdu.number,
                col_name,
                row
            );
            Ok(value)
        }
        Err(e) => {
            error!(
                "ERROR {} read_cell_string() filename: '{}' hdu: {} col_name: '{}' row '{}'",
                e,
                fits_fptr.file_path().display(),
                fits_table_hdu.number,
                col_name,
                row
            );

            Err(FitsError::ReadCellString {
                fits_filename: fits_fptr.file_path().to_path_buf(),
                hdu_num: fits_table_hdu.number + 1,
                row_num: row,
                col_name: col_name.to_string(),
            })
        }
    }
}

/// Given a FITS file pointer, and a HDU pointer, return the column index for colname.
///
/// # Arguments
///
/// * `fits_fptr` - A reference to the `FITSFile` object.
///
/// * `fits_tile_table_hdu` - A reference to the table HDU you want to find `col_name` in.
///
/// * `col_name` - String containing the keyword to read.
///
///
/// # Returns
///
/// * A Result containing the column index read, or an error.
///
pub fn get_table_col_index(
    fits_fptr: &mut FitsFile,
    fits_table_hdu: &FitsHdu,
    col_name: &str,
) -> Result<i32, FitsError> {
    find_table_col(fits_fptr, fits_table_hdu, col_name).map(|(col_num, _)| col_num)
}

/// Find a table column by name, ignoring case as cfitsio's `ffgcno` does
/// (`CASEINSEN`), returning its 1-based number and its description. A name
/// that matches no column, or more than one, is `TableColNotFound`.
fn find_table_col<'a>(
    fits_fptr: &FitsFile,
    fits_table_hdu: &'a FitsHdu,
    col_name: &str,
) -> Result<(i32, &'a ConcreteColumnDescription), FitsError> {
    if let HduInfo::TableInfo {
        column_descriptions,
        ..
    } = &fits_table_hdu.info
    {
        let mut matches = column_descriptions
            .iter()
            .enumerate()
            .filter(|(_, desc)| desc.name.eq_ignore_ascii_case(col_name));
        if let (Some((index, desc)), None) = (matches.next(), matches.next()) {
            return Ok((index as i32 + 1, desc));
        }
    }

    Err(FitsError::TableColNotFound {
        fits_filename: fits_fptr.file_path().to_path_buf(),
        hdu_num: fits_table_hdu.number,
        col_name: col_name.to_string(),
    })
}

/// Given a FITS file pointer, a HDU that belongs to it, and a keyword that may
/// or may not exist, pull out the value of the keyword, parsing it into the
/// desired type.
///
/// # Arguments
///
/// * `fits_fptr` - A reference to the `FITSFile` object.
///
/// * `hdu` - A reference to the HDU you want to find `keyword` in the header of.
///
/// * `keyword` - String containing the keyword to read.
///
///
/// # Returns
///
/// *  A Result containing an Option containing the value read or None if the key did not exist, or an error.
///
/// # Examples
///
/// ```
/// # use mwalib::*;
/// # fn main() -> Result<(), FitsError> {
/// let metafits = "test_files/1101503312_1_timestep/1101503312.metafits";
/// let mut fptr = fits_open!(&metafits)?;
/// let hdu = fits_open_hdu!(&mut fptr, 0)?;
/// let freq_centre: Option<f64> = get_optional_fits_key!(&mut fptr, &hdu, "FREQCENT")?;
/// assert_eq!(freq_centre, Some(154.24));
/// let not_real: Option<f64> = get_optional_fits_key!(&mut fptr, &hdu, "NOTREAL")?;
/// assert_eq!(not_real, None);
/// #     Ok(())
/// # }
/// ```
#[macro_export]
macro_rules! get_optional_fits_key {
    ($fptr:expr, $hdu:expr, $keyword:expr) => {
        $crate::_get_optional_fits_key($fptr, $hdu, $keyword, file!(), line!())
    };
}
